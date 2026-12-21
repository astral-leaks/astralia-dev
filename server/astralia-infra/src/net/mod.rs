pub mod gateway;
pub use astralia_core::crypto;

use astralia_core::{Limits, SessionKey};
use bytes::Bytes;
use std::net::SocketAddr;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, mpsc};

pub const DEFAULT_BIND: &str = "127.0.0.1:22112";
#[derive(Debug)]
pub enum NetworkEvent {
    Connected {
        session: SessionKey,
        address: SocketAddr,
    },
    Message {
        session: SessionKey,
        data: Bytes,
        credit: OwnedSemaphorePermit,
    },
    Disconnected {
        session: SessionKey,
    },
}
#[derive(Debug)]
pub enum NetworkCommand {
    Send {
        session: SessionKey,
        data: Bytes,
    },
    SendBatch {
        session: SessionKey,
        messages: Vec<Bytes>,
    },
    Close {
        session: SessionKey,
    },
    Negotiate {
        session: SessionKey,
        response: Bytes,
        key: crypto::WireKey,
    },
}
#[derive(Debug, Error)]
pub enum NetworkError {
    #[error("")]
    Io(#[from] std::io::Error),
    #[error("")]
    Transport(#[from] crate::kcp::TransportError),
    #[error("")]
    Config,
}
pub fn byte_budget(limits: Limits) -> Arc<Semaphore> {
    Arc::new(Semaphore::new(limits.mailbox_bytes))
}
pub fn channels(
    limits: Limits,
) -> (
    mpsc::Sender<NetworkEvent>,
    mpsc::Receiver<NetworkEvent>,
    mpsc::Sender<NetworkCommand>,
    mpsc::Receiver<NetworkCommand>,
) {
    let (event_tx, event_rx) = mpsc::channel(limits.mailbox_items);
    let (command_tx, command_rx) = mpsc::channel(limits.mailbox_items);
    (event_tx, event_rx, command_tx, command_rx)
}

pub mod control {
    use thiserror::Error;
    pub const CONTROL_BYTES: usize = 20;
    pub const CONNECT: u32 = 255;
    pub const CONNECT_RESPONSE: u32 = 325;
    pub const DISCONNECT: u32 = 404;
    pub const RESPONSE_MAGIC: u32 = 340_870_469;
    #[derive(Debug, PartialEq, Eq)]
    pub struct Control {
        pub kind: u32,
        pub conversation: u64,
        pub data: u32,
        pub magic: u32,
    }
    #[derive(Debug, Error)]
    #[error("")]
    pub struct ControlError;
    impl Control {
        pub fn decode(b: &[u8]) -> Result<Self, ControlError> {
            if b.len() != CONTROL_BYTES {
                return Err(ControlError);
            }
            let kind = u32::from_be_bytes(b[0..4].try_into().map_err(|_| ControlError)?);
            if !matches!(kind, CONNECT | CONNECT_RESPONSE | DISCONNECT) {
                return Err(ControlError);
            }
            let high = u32::from_le_bytes(b[4..8].try_into().map_err(|_| ControlError)?);
            let low = u32::from_le_bytes(b[8..12].try_into().map_err(|_| ControlError)?);
            let data = u32::from_be_bytes(b[12..16].try_into().map_err(|_| ControlError)?);
            let magic = u32::from_be_bytes(b[16..20].try_into().map_err(|_| ControlError)?);
            Ok(Self {
                kind,
                conversation: (u64::from(high) << 32) | u64::from(low),
                data,
                magic,
            })
        }
        pub fn encode(&self) -> [u8; CONTROL_BYTES] {
            let mut b = [0; CONTROL_BYTES];
            b[0..4].copy_from_slice(&self.kind.to_be_bytes());
            b[4..8].copy_from_slice(&((self.conversation >> 32) as u32).to_le_bytes());
            b[8..12].copy_from_slice(&(self.conversation as u32).to_le_bytes());
            b[12..16].copy_from_slice(&self.data.to_be_bytes());
            b[16..20].copy_from_slice(&self.magic.to_be_bytes());
            b
        }
        pub fn response(conversation: u64, data: u32) -> Self {
            Self {
                kind: CONNECT_RESPONSE,
                conversation,
                data,
                magic: RESPONSE_MAGIC,
            }
        }
    }
}

pub mod reactor {
    use crate::kcp::{Connection, WIRE_MTU};
    use crate::net::{
        NetworkCommand, NetworkError, NetworkEvent, byte_budget,
        control::{CONNECT, CONTROL_BYTES, Control, DISCONNECT},
    };
    use astralia_core::{Limits, SessionKey};
    use bytes::{Bytes, BytesMut};
    use std::{
        collections::{HashMap, VecDeque},
        net::SocketAddr,
        sync::Arc,
        time::{Duration, Instant},
    };
    use tokio::{
        net::UdpSocket,
        sync::{OwnedSemaphorePermit, Semaphore, mpsc},
        time::{MissedTickBehavior, interval},
    };

    struct Peer {
        session: SessionKey,
        conversation: u64,
        kcp: Connection,
        last_seen: Instant,
        handshake_at: Instant,
        message: BytesMut,
        key: Option<Arc<crate::net::crypto::WireKey>>,
        pending: VecDeque<Pending>,
    }
    struct Pending {
        data: Bytes,
        key: Option<Arc<crate::net::crypto::WireKey>>,
        _bytes: OwnedSemaphorePermit,
        _item: OwnedSemaphorePermit,
    }
    const DRAIN_MESSAGES: usize = 64;
    #[derive(Default, Debug)]
    pub struct Metrics {
        pub datagrams: u64,
        pub messages: u64,
        pub malformed: u64,
        pub overload: u64,
        pub active: usize,
    }

    pub async fn run(
        socket: UdpSocket,
        limits: Limits,
        events: mpsc::Sender<NetworkEvent>,
        commands: mpsc::Receiver<NetworkCommand>,
    ) -> Result<Metrics, NetworkError> {
        run_with_dispatch_key(socket, limits, events, commands, None).await
    }
    pub async fn run_with_dispatch_key(
        socket: UdpSocket,
        limits: Limits,
        events: mpsc::Sender<NetworkEvent>,
        mut commands: mpsc::Receiver<NetworkCommand>,
        dispatch_key: Option<Arc<crate::net::crypto::WireKey>>,
    ) -> Result<Metrics, NetworkError> {
        let limits = limits.validate().map_err(|_| NetworkError::Config)?;
        let budget = byte_budget(limits);
        let output_bytes = byte_budget(limits);
        let output_items = Arc::new(Semaphore::new(limits.mailbox_items));
        let mut peers: HashMap<SocketAddr, Peer> = HashMap::with_capacity(limits.max_sessions);
        let mut free: Vec<u32> = (0..limits.max_sessions as u32).rev().collect();
        let mut generation = 0u64;
        let mut routes = vec![None; limits.max_sessions];
        let mut closed = Vec::with_capacity(limits.max_sessions);
        let mut retiring = Vec::with_capacity(limits.max_sessions);
        let start = Instant::now();
        let mut tick = interval(Duration::from_millis(20));
        tick.set_missed_tick_behavior(MissedTickBehavior::Skip);
        let mut receive = [0u8; WIRE_MTU + 1];
        let mut metrics = Metrics::default();
        loop {
            tokio::select! {
                received = socket.recv_from(&mut receive) => {
                    let (n, address) = match received {
                        Ok(packet) => packet,
                        Err(error) if temporary_send_pressure(&error) => {
                            metrics.overload += 1;
                            continue;
                        },
                        Err(error) => return Err(error.into()),
                    };
                    metrics.datagrams += 1;
                    if n == CONTROL_BYTES {
                        let Ok(control) = Control::decode(&receive[..n]) else {
                            metrics.malformed += 1;
                            continue;
                        };
                        if control.kind == CONNECT {
                            if let Some(peer) = peers.get_mut(&address) {
                                if peer.handshake_at.elapsed() < Duration::from_millis(250) {
                                    continue;
                                }
                                peer.handshake_at = Instant::now();
                                send_control(
                                    &socket,
                                    &Control::response(peer.conversation, control.data).encode(),
                                    address,
                                )
                                .await?;
                                continue;
                            }
                            let Some(slot) = free.pop() else {
                                metrics.overload += 1;
                                continue;
                            };
                            let Some(next) = generation.checked_add(1) else {
                                return Err(NetworkError::Config);
                            };
                            generation = next;
                            let session = SessionKey { slot, generation };
                            let mut conversation = rand::random::<u64>();
                            while peers.values().any(|p| p.conversation == conversation) {
                                conversation = rand::random();
                            }
                            let kcp = Connection::new(conversation)?;
                            if events
                                .try_send(NetworkEvent::Connected { session, address })
                                .is_err()
                            {
                                free.push(slot);
                                metrics.overload += 1;
                                continue;
                            }
                            peers.insert(
                                address,
                                Peer {
                                    session,
                                    conversation,
                                    kcp,
                                    last_seen: Instant::now(),
                                    handshake_at: Instant::now(),
                                    message: BytesMut::with_capacity(4096),
                                    key: dispatch_key.clone(),
                                    pending: VecDeque::new(),
                                },
                            );
                            routes[slot as usize] = Some(address);
                            send_control(
                                &socket,
                                &Control::response(conversation, control.data).encode(),
                                address,
                            )
                            .await?;
                        } else if control.kind == DISCONNECT
                            && peers
                                .get(&address)
                                .is_some_and(|p| p.conversation == control.conversation)
                        {
                            remove_peer(&mut peers, &mut retiring, &mut routes, address);
                        }
                        continue;
                    }
                    if n > WIRE_MTU {
                        metrics.malformed += 1;
                        continue;
                    }
                    let Some(peer) = peers.get_mut(&address) else {
                        continue;
                    };
                    if let Err(error) = peer.kcp.input(&receive[..n]) {
                        if matches!(error, crate::kcp::TransportError::Budget) {
                            metrics.overload += 1;
                        } else {
                            metrics.malformed += 1;
                        }
                        continue;
                    }
                    peer.last_seen = Instant::now();
                    let mut disconnect = false;
                    for _ in 0..64 {
                        match peer.kcp.receive_into(&mut peer.message) {
                            Ok(true) => {},
                            Ok(false) => break,
                            Err(_) => {
                                disconnect = true;
                                break;
                            },
                        }
                        if let Some(key) = &peer.key {
                            crate::net::crypto::xor_in_place(&mut peer.message, key.as_bytes());
                        }
                        let Ok(credit) = budget
                            .clone()
                            .try_acquire_many_owned(peer.message.len() as u32)
                        else {
                            metrics.overload += 1;
                            disconnect = true;
                            break;
                        };
                        let data = peer.message.split().freeze();
                        if events
                            .try_send(NetworkEvent::Message {
                                session: peer.session,
                                data,
                                credit,
                            })
                            .is_err()
                        {
                            metrics.overload += 1;
                            disconnect = true;
                            break;
                        }
                        metrics.messages += 1;
                    }
                    if disconnect {
                        remove_peer(&mut peers, &mut retiring, &mut routes, address);
                    }
                },
                command = commands.recv() => {
                    let Some(command) = command else {
                        break;
                    };
                    match command {
                        NetworkCommand::Send { session, data } => {
                            if let Some(address) = route(&routes, &peers, session) {
                                let peer = peers.get_mut(&address);
                                if enqueue(peer, data, &output_bytes, &output_items).is_err() {
                                    metrics.overload += 1;
                                    remove_peer(&mut peers, &mut retiring, &mut routes, address);
                                } else if flush_peer(
                                    &socket,
                                    peers.get_mut(&address),
                                    address,
                                    start.elapsed().as_millis() as u32,
                                )
                                .await
                                .is_err()
                                {
                                    remove_peer(&mut peers, &mut retiring, &mut routes, address);
                                }
                            }
                        },
                        NetworkCommand::SendBatch { session, messages } => {
                            if let Some(address) = route(&routes, &peers, session) {
                                let Some(peer) = peers.get_mut(&address) else {
                                    continue;
                                };
                                if messages
                                    .into_iter()
                                    .try_for_each(|data| {
                                        enqueue(Some(peer), data, &output_bytes, &output_items)
                                    })
                                    .is_err()
                                {
                                    metrics.overload += 1;
                                    remove_peer(&mut peers, &mut retiring, &mut routes, address);
                                } else if flush_peer(
                                    &socket,
                                    Some(peer),
                                    address,
                                    start.elapsed().as_millis() as u32,
                                )
                                .await
                                .is_err()
                                {
                                    remove_peer(&mut peers, &mut retiring, &mut routes, address);
                                }
                            }
                        },
                        NetworkCommand::Negotiate {
                            session,
                            response,
                            key,
                        } => {
                            if let Some(address) = route(&routes, &peers, session) {
                                if enqueue(
                                    peers.get_mut(&address),
                                    response,
                                    &output_bytes,
                                    &output_items,
                                )
                                .is_err()
                                {
                                    metrics.overload += 1;
                                    remove_peer(&mut peers, &mut retiring, &mut routes, address);
                                } else {
                                    if let Some(peer) = peers.get_mut(&address) {
                                        peer.key = Some(Arc::new(key));
                                    }
                                    if flush_peer(
                                        &socket,
                                        peers.get_mut(&address),
                                        address,
                                        start.elapsed().as_millis() as u32,
                                    )
                                    .await
                                    .is_err()
                                    {
                                        remove_peer(
                                            &mut peers,
                                            &mut retiring,
                                            &mut routes,
                                            address,
                                        );
                                    }
                                }
                            }
                        },
                        NetworkCommand::Close { session } => {
                            if let Some(a) = route(&routes, &peers, session) {
                                remove_peer(&mut peers, &mut retiring, &mut routes, a);
                            }
                        },
                    }
                },
                _ = tick.tick() => {
                    let mut index = 0;
                    while index < retiring.len() {
                        let key = retiring[index];
                        if events
                            .try_send(NetworkEvent::Disconnected { session: key })
                            .is_ok()
                        {
                            free.push(key.slot);
                            retiring.swap_remove(index);
                        } else {
                            index += 1;
                        }
                    }
                    let now = start.elapsed().as_millis() as u32;
                    closed.clear();
                    for (address, peer) in &mut peers {
                        if peer.last_seen.elapsed() > limits.idle_timeout
                            || drain(peer).is_err()
                            || peer.kcp.update(now).is_err()
                        {
                            closed.push(*address);
                            continue;
                        }
                        emit_datagrams(&mut peer.kcp, |packet| {
                            send_packet(&socket, packet, *address)
                        })
                        .await?;
                    }
                    for address in closed.drain(..) {
                        remove_peer(&mut peers, &mut retiring, &mut routes, address);
                    }
                    metrics.active = peers.len();
                },
            }
        }
        Ok(metrics)
    }

    fn remove_peer(
        peers: &mut HashMap<SocketAddr, Peer>,
        retiring: &mut Vec<SessionKey>,
        routes: &mut [Option<SocketAddr>],
        address: SocketAddr,
    ) {
        if let Some(peer) = peers.remove(&address) {
            routes[peer.session.slot as usize] = None;
            retiring.push(peer.session);
        }
    }

    fn route(
        routes: &[Option<SocketAddr>],
        peers: &HashMap<SocketAddr, Peer>,
        session: SessionKey,
    ) -> Option<SocketAddr> {
        let address = (*routes.get(session.slot as usize)?)?;
        peers
            .get(&address)
            .filter(|p| p.session == session)
            .map(|_| address)
    }
    fn enqueue(
        peer: Option<&mut Peer>,
        data: Bytes,
        bytes: &Arc<Semaphore>,
        items: &Arc<Semaphore>,
    ) -> Result<(), NetworkError> {
        let Some(peer) = peer else {
            return Ok(());
        };
        peer.kcp.can_send(data.len())?;
        let size = u32::try_from(data.len()).map_err(|_| crate::kcp::TransportError::Budget)?;
        let credit = bytes
            .clone()
            .try_acquire_many_owned(size)
            .map_err(|_| crate::kcp::TransportError::Budget)?;
        let item = items
            .clone()
            .try_acquire_owned()
            .map_err(|_| crate::kcp::TransportError::Budget)?;
        peer.pending.push_back(Pending {
            data,
            key: peer.key.clone(),
            _bytes: credit,
            _item: item,
        });
        drain(peer)
    }
    fn drain(peer: &mut Peer) -> Result<(), NetworkError> {
        for _ in 0..DRAIN_MESSAGES {
            let Some(front) = peer.pending.front() else {
                break;
            };
            if !peer.kcp.can_send(front.data.len())? {
                break;
            }
            let Some(pending) = peer.pending.pop_front() else {
                break;
            };
            if let Some(key) = &pending.key {
                let mut owned = pending
                    .data
                    .try_into_mut()
                    .unwrap_or_else(|shared| BytesMut::from(shared.as_ref()));
                crate::net::crypto::xor_in_place(&mut owned, key.as_bytes());
                peer.kcp.send(&owned)?;
            } else {
                peer.kcp.send(&pending.data)?;
            }
        }
        Ok(())
    }

    async fn flush_peer(
        socket: &UdpSocket,
        peer: Option<&mut Peer>,
        address: SocketAddr,
        now: u32,
    ) -> Result<(), NetworkError> {
        if let Some(peer) = peer {
            drain(peer)?;
            peer.kcp.flush_now(now)?;
            emit_datagrams(&mut peer.kcp, |packet| send_packet(socket, packet, address)).await?;
        }
        Ok(())
    }

    fn temporary_send_pressure(error: &std::io::Error) -> bool {
        matches!(
            error.kind(),
            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted
        ) || matches!(error.raw_os_error(), Some(code) if
            (cfg!(target_os = "macos") && code == 55)
            || (cfg!(any(target_os = "linux", target_os = "android")) && code == 105)
            || (cfg!(windows) && code == 10055))
    }

    async fn send_control(
        socket: &UdpSocket,
        packet: &[u8],
        address: SocketAddr,
    ) -> Result<(), NetworkError> {
        match socket.send_to(packet, address).await {
            Ok(_) => Ok(()),
            Err(error) if temporary_send_pressure(&error) => Ok(()),
            Err(error) => Err(error.into()),
        }
    }

    async fn send_packet(
        socket: &UdpSocket,
        packet: Bytes,
        address: SocketAddr,
    ) -> std::io::Result<usize> {
        socket.send_to(&packet, address).await
    }

    async fn emit_datagrams<S, F>(
        connection: &mut Connection,
        mut send: S,
    ) -> Result<(), NetworkError>
    where
        S: FnMut(Bytes) -> F,
        F: std::future::Future<Output = std::io::Result<usize>>,
    {
        while let Some(packet) = connection.pop_datagram() {
            match send(packet).await {
                Ok(_) => {}
                Err(error) if temporary_send_pressure(&error) => {
                    while connection.pop_datagram().is_some() {}
                    return Ok(());
                }
                Err(error) => return Err(error.into()),
            }
        }
        Ok(())
    }
}

pub mod kcp {
    use bytes::{BufMut, Bytes, BytesMut};
    use kcp::Kcp;
    use std::io::{self, Write};
    use thiserror::Error;
    use tokio::sync::mpsc;
    use xxhash_rust::xxh3::xxh3_64;

    pub const WIRE_HEADER: usize = 32;
    pub const STANDARD_HEADER: usize = 24;
    pub const WIRE_MTU: usize = 1400;
    pub const MAX_MESSAGE: usize = 336 * 1024;
    const WINDOW: u16 = 256;
    const MAX_FRAGMENT: u8 = 250;
    const MAX_SEGMENTS_PER_UPDATE: usize = 512;
    const OUTPUT_CAPACITY: usize = 512;
    const INTERNAL_CONV: u32 = 1;

    pub fn max_send_message() -> usize {
        static LIMIT: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        *LIMIT.get_or_init(|| {
            let engine = Kcp::new(INTERNAL_CONV, io::sink());
            let fragments = (engine.rcv_wnd() - 1).min(WINDOW);
            usize::from(fragments) * (WIRE_MTU - WIRE_HEADER)
        })
    }

    #[derive(Debug, Error)]
    pub enum TransportError {
        #[error("")]
        Malformed,
        #[error("")]
        Conversation,
        #[error("")]
        Budget,
        #[error("")]
        Kcp(#[from] kcp::Error),
    }

    #[derive(Debug)]
    struct Output {
        conversation: u64,
        tx: mpsc::Sender<Bytes>,
    }
    impl Write for Output {
        fn write(&mut self, standard: &[u8]) -> io::Result<usize> {
            let mut rest = standard;
            let mut packet = BytesMut::with_capacity(WIRE_MTU);
            while !rest.is_empty() {
                if rest.len() < STANDARD_HEADER {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                let len = u32::from_le_bytes([rest[20], rest[21], rest[22], rest[23]]) as usize;
                let segment_size = STANDARD_HEADER
                    .checked_add(len)
                    .ok_or(io::ErrorKind::InvalidData)?;
                let segment = rest.get(..segment_size).ok_or(io::ErrorKind::InvalidData)?;
                if WIRE_HEADER + len > WIRE_MTU {
                    return Err(io::ErrorKind::InvalidData.into());
                }
                if packet.len() + WIRE_HEADER + len > WIRE_MTU {
                    self.tx
                        .try_send(packet.split().freeze())
                        .map_err(|_| io::ErrorKind::WouldBlock)?;
                }
                packet.put_u64(self.conversation);
                packet.extend_from_slice(&segment[4..STANDARD_HEADER]);
                let check = if segment[4] == 81 {
                    xxh3_64(&segment[STANDARD_HEADER..]) as u32
                } else {
                    0
                };
                packet.put_u32_le(check);
                packet.extend_from_slice(&segment[STANDARD_HEADER..]);
                rest = &rest[segment_size..];
            }
            if !packet.is_empty() {
                self.tx
                    .try_send(packet.freeze())
                    .map_err(|_| io::ErrorKind::WouldBlock)?;
            }
            Ok(standard.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[derive(Debug)]
    pub struct Connection {
        conversation: u64,
        engine: Kcp<Output>,
        outgoing: mpsc::Receiver<Bytes>,
        input_scratch: BytesMut,
        segments_since_update: usize,
    }
    impl Connection {
        pub fn new(conversation: u64) -> Result<Self, TransportError> {
            let (tx, outgoing) = mpsc::channel(OUTPUT_CAPACITY);
            let mut engine = Kcp::new(INTERNAL_CONV, Output { conversation, tx });
            engine.set_mtu(WIRE_MTU - (WIRE_HEADER - STANDARD_HEADER))?;
            engine.set_wndsize(WINDOW, WINDOW);
            engine.set_nodelay(true, 20, 2, true);
            engine.set_maximum_resend_times(20);
            Ok(Self {
                conversation,
                engine,
                outgoing,
                input_scratch: BytesMut::with_capacity(WIRE_MTU),
                segments_since_update: 0,
            })
        }
        pub fn input(&mut self, wire: &[u8]) -> Result<(), TransportError> {
            if wire.len() > WIRE_MTU || wire.is_empty() {
                return Err(TransportError::Budget);
            }
            let mut rest = wire;
            let mut count = 0;
            while !rest.is_empty() {
                if rest.len() < WIRE_HEADER {
                    return Err(TransportError::Malformed);
                }
                let conv = u64::from_be_bytes(
                    rest[..8]
                        .try_into()
                        .map_err(|_| TransportError::Malformed)?,
                );
                if conv != self.conversation {
                    return Err(TransportError::Conversation);
                }
                if !matches!(rest[8], 81..=84) || rest[9] > MAX_FRAGMENT {
                    return Err(TransportError::Malformed);
                }
                let len = u32::from_le_bytes(
                    rest[24..28]
                        .try_into()
                        .map_err(|_| TransportError::Malformed)?,
                ) as usize;
                if len > WIRE_MTU - WIRE_HEADER || (rest[8] != 81 && len != 0) {
                    return Err(TransportError::Malformed);
                }
                let total = WIRE_HEADER
                    .checked_add(len)
                    .ok_or(TransportError::Malformed)?;
                rest = rest.get(total..).ok_or(TransportError::Malformed)?;
                count += 1;
            }
            if self.segments_since_update + count > MAX_SEGMENTS_PER_UPDATE {
                return Err(TransportError::Budget);
            }
            self.input_scratch.clear();
            rest = wire;
            while !rest.is_empty() {
                let len = u32::from_le_bytes(
                    rest[24..28]
                        .try_into()
                        .map_err(|_| TransportError::Malformed)?,
                ) as usize;
                self.input_scratch.put_u32_le(INTERNAL_CONV);
                self.input_scratch.extend_from_slice(&rest[8..28]);
                self.input_scratch
                    .extend_from_slice(&rest[WIRE_HEADER..WIRE_HEADER + len]);
                rest = &rest[WIRE_HEADER + len..];
            }
            self.segments_since_update += count;
            self.engine.input(&self.input_scratch)?;
            Ok(())
        }
        pub fn send(&mut self, message: &[u8]) -> Result<(), TransportError> {
            if !self.can_send(message.len())? {
                return Err(TransportError::Budget);
            }
            self.engine.send(message)?;
            Ok(())
        }
        pub fn can_send(&self, bytes: usize) -> Result<bool, TransportError> {
            if bytes == 0 || bytes > max_send_message() {
                return Err(TransportError::Budget);
            }
            Ok(self.engine.wait_snd() + bytes.div_ceil(self.engine.mss()) <= WINDOW as usize)
        }
        pub fn update(&mut self, now_ms: u32) -> Result<(), TransportError> {
            self.segments_since_update = 0;
            self.engine.update(now_ms)?;
            if self.engine.is_dead_link() {
                return Err(TransportError::Budget);
            }
            Ok(())
        }
        pub fn flush_now(&mut self, now_ms: u32) -> Result<(), TransportError> {
            self.engine.update(now_ms)?;
            self.engine.flush()?;
            if self.engine.is_dead_link() {
                return Err(TransportError::Budget);
            }
            Ok(())
        }
        pub fn receive_into(&mut self, out: &mut BytesMut) -> Result<bool, TransportError> {
            let size = match self.engine.peeksize() {
                Ok(size) => size,
                Err(kcp::Error::RecvQueueEmpty | kcp::Error::ExpectingFragment) => {
                    return Ok(false);
                }
                Err(e) => return Err(e.into()),
            };
            if size > MAX_MESSAGE {
                return Err(TransportError::Budget);
            }
            out.clear();
            out.resize(size, 0);
            let received = self.engine.recv(out)?;
            out.truncate(received);
            Ok(true)
        }
        pub fn pop_datagram(&mut self) -> Option<Bytes> {
            self.outgoing.try_recv().ok()
        }
        pub fn check(&self, now_ms: u32) -> u32 {
            self.engine.check(now_ms)
        }
    }
}
