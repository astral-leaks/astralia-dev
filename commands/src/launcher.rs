#![allow(dead_code)]

#[cfg(all(target_os = "macos", wine_startup_network))]
mod wine_startup_network {
    use std::ffi::{c_char, c_int, c_void};

    const AF_INET: u8 = 2;
    const ECONNREFUSED: c_int = 61;
    const AI_NUMERICHOST: c_int = 0x4;
    const EAI_NONAME: c_int = 8;

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct SockAddr {
        pub sa_len: u8,
        pub sa_family: u8,
        pub sa_data: [u8; 14],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct SockAddrIn {
        sin_len: u8,
        sin_family: u8,
        sin_port: u16,
        sin_addr: u32,
        sin_zero: [u8; 8],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct AddrInfo {
        ai_flags: c_int,
        ai_family: c_int,
        ai_socktype: c_int,
        ai_protocol: c_int,
        ai_addrlen: u32,
        _pad: u32,
        ai_canonname: *mut c_char,
        ai_addr: *mut SockAddr,
        ai_next: *mut AddrInfo,
    }

    unsafe extern "C" {
        fn connect(fd: c_int, address: *const SockAddr, length: u32) -> c_int;
        fn getaddrinfo(
            host: *const c_char,
            service: *const c_char,
            hints: *const AddrInfo,
            result: *mut *mut AddrInfo,
        ) -> c_int;
        fn inet_pton(af: c_int, src: *const c_char, dst: *mut c_void) -> c_int;
        fn getenv(name: *const c_char) -> *const c_char;
        fn __error() -> *mut c_int;
    }

    unsafe extern "C" fn startup_connect(
        fd: c_int,
        address: *const SockAddr,
        length: u32,
    ) -> c_int {
        unsafe {
            let endpoint = getenv(b"ASTRALIA_SKIP_STARTUP_HTTPS\0".as_ptr() as *const c_char);
            let mut blocked: u32 = 0;
            if !endpoint.is_null()
                && !address.is_null()
                && (length as usize) >= std::mem::size_of::<SockAddrIn>()
                && (*address).sa_family == AF_INET
                && inet_pton(
                    AF_INET as c_int,
                    endpoint,
                    (&mut blocked as *mut u32) as *mut c_void,
                ) == 1
            {
                let ipv4 = &*(address as *const SockAddrIn);
                if ipv4.sin_port == 443u16.to_be() && ipv4.sin_addr == blocked {
                    *__error() = ECONNREFUSED;
                    return -1;
                }
            }
            connect(fd, address, length)
        }
    }

    unsafe extern "C" fn startup_getaddrinfo(
        host: *const c_char,
        service: *const c_char,
        hints: *const AddrInfo,
        result: *mut *mut AddrInfo,
    ) -> c_int {
        unsafe {
            let local = getenv(b"ASTRALIA_LOCAL_DNS_ADDRESS\0".as_ptr() as *const c_char);
            if host.is_null() || local.is_null() {
                return getaddrinfo(host, service, hints, result);
            }
            let mut numeric = if !hints.is_null() {
                *hints
            } else {
                std::mem::zeroed()
            };
            numeric.ai_flags |= AI_NUMERICHOST;
            let status = getaddrinfo(host, service, &numeric, result);
            if status != EAI_NONAME || (!hints.is_null() && ((*hints).ai_flags & AI_NUMERICHOST) != 0)
            {
                return status;
            }
            getaddrinfo(local, service, &numeric, result)
        }
    }

    #[repr(C)]
    struct Interpose<T> {
        replacement: T,
        original: T,
    }

    unsafe impl<T> Sync for Interpose<T> {}

    #[used]
    #[unsafe(link_section = "__DATA,__interpose")]
    static STARTUP_NETWORK: Interpose<unsafe extern "C" fn(c_int, *const SockAddr, u32) -> c_int> =
        Interpose {
            replacement: startup_connect,
            original: connect,
        };

    #[used]
    #[unsafe(link_section = "__DATA,__interpose")]
    static STARTUP_DNS: Interpose<
        unsafe extern "C" fn(
            *const c_char,
            *const c_char,
            *const AddrInfo,
            *mut *mut AddrInfo,
        ) -> c_int,
    > = Interpose {
        replacement: startup_getaddrinfo,
        original: getaddrinfo,
    };
}

#[cfg(not(wine_startup_network))]
#[path = "../../server/astralia-server/src/settings.rs"]
mod settings;

#[cfg(not(wine_startup_network))]
mod app {
    use rusqlite::{Connection, OpenFlags};
    use serde_json::{Map, Value, json};
    use sha2::{Digest, Sha256};
    use std::collections::{BTreeMap, BTreeSet};
    use std::env;
    use std::ffi::OsStr;
    use std::fs::{self, File, OpenOptions};
    use std::io::{Read, Write};
    use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream};
    use std::path::{Component, Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::thread;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    type LResult<T> = Result<T, i32>;

    const LOCAL_SDK_LIFETIME: i64 = 30 * 24 * 60 * 60;
    const LOCAL_GAME_LIFETIME: i64 = 60 * 60;
    #[cfg(target_os = "macos")]
    const LOCAL_NETWORK_POLICY: &[u8] = b"\n    (version 1)\n    (allow default)\n    (deny network-outbound (literal \"/private/var/run/mDNSResponder\"))\n    (deny network-outbound (remote ip \"*:*\"))\n    (allow network-outbound (remote ip \"localhost:*\"))\n\0";

    #[cfg(target_os = "macos")]
    #[link(name = "ApplicationServices", kind = "framework")]
    #[link(name = "IOKit", kind = "framework")]
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CGEventTapCreate(
            tap: u32,
            place: u32,
            options: u32,
            events_of_interest: u64,
            callback: unsafe extern "C" fn(
                *mut std::ffi::c_void,
                u32,
                *mut std::ffi::c_void,
                *mut std::ffi::c_void,
            ) -> *mut std::ffi::c_void,
            user_info: *mut std::ffi::c_void,
        ) -> *mut std::ffi::c_void;
        fn CGEventTapEnable(tap: *mut std::ffi::c_void, enable: bool);
        fn CGEventGetIntegerValueField(event: *mut std::ffi::c_void, field: u32) -> i64;
        fn CGEventSourceButtonState(state_id: i32, button: u32) -> bool;
        fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> *const std::ffi::c_void;
        static kCGWindowOwnerPID: *const std::ffi::c_void;
        static kCGWindowLayer: *const std::ffi::c_void;

        fn CFRunLoopGetCurrent() -> *mut std::ffi::c_void;
        fn CFMachPortCreateRunLoopSource(
            allocator: *const std::ffi::c_void,
            port: *mut std::ffi::c_void,
            order: isize,
        ) -> *mut std::ffi::c_void;
        fn CFRunLoopAddSource(
            rl: *mut std::ffi::c_void,
            source: *mut std::ffi::c_void,
            mode: *const std::ffi::c_void,
        );
        fn CFRunLoopRemoveSource(
            rl: *mut std::ffi::c_void,
            source: *mut std::ffi::c_void,
            mode: *const std::ffi::c_void,
        );
        fn CFRunLoopRunInMode(
            mode: *const std::ffi::c_void,
            seconds: f64,
            return_after_source_handled: u8,
        ) -> i32;
        fn CFRelease(cf: *const std::ffi::c_void);
        fn CFArrayGetCount(array: *const std::ffi::c_void) -> isize;
        fn CFArrayGetValueAtIndex(
            array: *const std::ffi::c_void,
            idx: isize,
        ) -> *const std::ffi::c_void;
        fn CFDictionaryGetValue(
            dict: *const std::ffi::c_void,
            key: *const std::ffi::c_void,
        ) -> *const std::ffi::c_void;
        fn CFNumberGetValue(
            number: *const std::ffi::c_void,
            the_type: isize,
            value_ptr: *mut std::ffi::c_void,
        ) -> u8;
        fn CFDictionaryCreateMutable(
            allocator: *const std::ffi::c_void,
            capacity: isize,
            key_cb: *const std::ffi::c_void,
            val_cb: *const std::ffi::c_void,
        ) -> *mut std::ffi::c_void;
        fn CFDictionarySetValue(
            dict: *mut std::ffi::c_void,
            key: *const std::ffi::c_void,
            value: *const std::ffi::c_void,
        );
        fn CFNumberCreate(
            allocator: *const std::ffi::c_void,
            the_type: isize,
            value_ptr: *const std::ffi::c_void,
        ) -> *const std::ffi::c_void;
        fn CFArrayCreate(
            allocator: *const std::ffi::c_void,
            values: *const *const std::ffi::c_void,
            num_values: isize,
            callbacks: *const std::ffi::c_void,
        ) -> *const std::ffi::c_void;
        fn CFStringCreateWithCString(
            alloc: *const std::ffi::c_void,
            c_str: *const std::ffi::c_char,
            encoding: u32,
        ) -> *const std::ffi::c_void;
        static kCFAllocatorDefault: *const std::ffi::c_void;
        static kCFRunLoopDefaultMode: *const std::ffi::c_void;
        static kCFTypeDictionaryKeyCallBacks: u8;
        static kCFTypeDictionaryValueCallBacks: u8;
        static kCFTypeArrayCallBacks: u8;

        fn IOHIDManagerCreate(
            allocator: *const std::ffi::c_void,
            options: u32,
        ) -> *mut std::ffi::c_void;
        fn IOHIDManagerSetDeviceMatching(
            manager: *mut std::ffi::c_void,
            matching: *const std::ffi::c_void,
        );
        fn IOHIDManagerSetInputValueMatchingMultiple(
            manager: *mut std::ffi::c_void,
            multiple: *const std::ffi::c_void,
        );
        fn IOHIDManagerRegisterInputValueCallback(
            manager: *mut std::ffi::c_void,
            callback: unsafe extern "C" fn(
                *mut std::ffi::c_void,
                i32,
                *mut std::ffi::c_void,
                *mut std::ffi::c_void,
            ),
            context: *mut std::ffi::c_void,
        );
        fn IOHIDManagerScheduleWithRunLoop(
            manager: *mut std::ffi::c_void,
            run_loop: *mut std::ffi::c_void,
            run_loop_mode: *const std::ffi::c_void,
        );
        fn IOHIDManagerUnscheduleFromRunLoop(
            manager: *mut std::ffi::c_void,
            run_loop: *mut std::ffi::c_void,
            run_loop_mode: *const std::ffi::c_void,
        );
        fn IOHIDManagerOpen(manager: *mut std::ffi::c_void, options: u32) -> i32;
        fn IOHIDManagerClose(manager: *mut std::ffi::c_void, options: u32) -> i32;
        fn IOHIDValueGetIntegerValue(value: *mut std::ffi::c_void) -> isize;
        fn IOHIDValueGetElement(value: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
        fn IOHIDElementGetUsagePage(element: *mut std::ffi::c_void) -> u32;
        fn IOHIDElementGetUsage(element: *mut std::ffi::c_void) -> u32;
        fn IOHIDElementGetDevice(element: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
        fn IOHIDDeviceConformsTo(
            device: *mut std::ffi::c_void,
            usage_page: u32,
            usage: u32,
        ) -> u8;

        fn proc_pidpath(
            pid: i32,
            buffer: *mut std::ffi::c_void,
            buffersize: u32,
        ) -> i32;
        fn proc_pidinfo(
            pid: i32,
            flavor: i32,
            arg: u64,
            buffer: *mut std::ffi::c_void,
            buffersize: i32,
        ) -> i32;
        fn sandbox_init(
            profile: *const std::ffi::c_char,
            flags: u64,
            errorbuf: *mut *mut std::ffi::c_char,
        ) -> i32;
        fn sandbox_free_error(errorbuf: *mut std::ffi::c_char);
        fn fcopyfile(
            from: i32,
            to: i32,
            state: *mut std::ffi::c_void,
            flags: u32,
        ) -> i32;
        fn arc4random_buf(buf: *mut std::ffi::c_void, nbytes: usize);
    }

    #[cfg(windows)]
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateFileW(
            lp_file_name: *const u16,
            dw_desired_access: u32,
            dw_share_mode: u32,
            lp_security_attributes: *const std::ffi::c_void,
            dw_creation_disposition: u32,
            dw_flags_and_attributes: u32,
            h_template_file: *mut std::ffi::c_void,
        ) -> *mut std::ffi::c_void;
        fn CloseHandle(h_object: *mut std::ffi::c_void) -> i32;
        fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> *mut std::ffi::c_void;
        fn Process32FirstW(
            h_snapshot: *mut std::ffi::c_void,
            lppe: *mut ProcessEntry32W,
        ) -> i32;
        fn Process32NextW(
            h_snapshot: *mut std::ffi::c_void,
            lppe: *mut ProcessEntry32W,
        ) -> i32;
        fn OpenProcess(
            dw_desired_access: u32,
            b_inherit_handle: i32,
            dw_process_id: u32,
        ) -> *mut std::ffi::c_void;
        fn QueryFullProcessImageNameW(
            h_process: *mut std::ffi::c_void,
            dw_flags: u32,
            lp_exe_name: *mut u16,
            lpdw_size: *mut u32,
        ) -> i32;
        fn GetProcessTimes(
            h_process: *mut std::ffi::c_void,
            lp_creation_time: *mut FileTime,
            lp_exit_time: *mut FileTime,
            lp_kernel_time: *mut FileTime,
            lp_user_time: *mut FileTime,
        ) -> i32;
        fn TerminateProcess(h_process: *mut std::ffi::c_void, u_exit_code: u32) -> i32;
        fn GetExitCodeProcess(h_process: *mut std::ffi::c_void, lp_exit_code: *mut u32) -> i32;
    }

    #[cfg(windows)]
    #[link(name = "user32")]
    unsafe extern "system" {
        fn EnumWindows(
            lp_enum_func: unsafe extern "system" fn(*mut std::ffi::c_void, isize) -> i32,
            l_param: isize,
        ) -> i32;
        fn GetWindowThreadProcessId(
            h_wnd: *mut std::ffi::c_void,
            lpdw_process_id: *mut u32,
        ) -> u32;
        fn GetAsyncKeyState(v_key: i32) -> i16;
    }

    #[cfg(windows)]
    #[link(name = "bcrypt")]
    unsafe extern "system" {
        fn BCryptGenRandom(
            h_algorithm: *mut std::ffi::c_void,
            pb_buffer: *mut u8,
            cb_buffer: u32,
            dw_flags: u32,
        ) -> i32;
    }

    #[cfg(windows)]
    #[link(name = "iphlpapi")]
    unsafe extern "system" {
        fn GetExtendedTcpTable(
            p_tcp_table: *mut std::ffi::c_void,
            pdw_size: *mut u32,
            b_order: i32,
            ul_af: u32,
            table_class: u32,
            reserved: u32,
        ) -> u32;
    }

    #[cfg(windows)]
    #[repr(C)]
    struct ProcessEntry32W {
        dw_size: u32,
        cnt_usage: u32,
        th32_process_id: u32,
        th32_default_heap_id: usize,
        th32_module_id: u32,
        cnt_threads: u32,
        th32_parent_process_id: u32,
        pc_pri_class_base: i32,
        dw_flags: u32,
        sz_exe_file: [u16; 260],
    }

    #[cfg(windows)]
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    #[cfg(windows)]
    #[repr(C)]
    struct MibTcpRowOwnerPid {
        dw_state: u32,
        dw_local_addr: u32,
        dw_local_port: u32,
        dw_remote_addr: u32,
        dw_remote_port: u32,
        dw_owning_pid: u32,
    }

    #[cfg(windows)]
    #[repr(C)]
    struct MibTcp6RowOwnerPid {
        uc_local_addr: [u8; 16],
        dw_local_scope_id: u32,
        dw_local_port: u32,
        uc_remote_addr: [u8; 16],
        dw_remote_scope_id: u32,
        dw_remote_port: u32,
        dw_state: u32,
        dw_owning_pid: u32,
    }

    #[cfg(windows)]
    fn wide_path(path: &Path) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt;
        path.as_os_str().encode_wide().chain(Some(0)).collect()
    }

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    struct ProcIdentity {
        uid: u32,
        start_sec: u64,
        start_usec: u64,
    }

    struct PeImage {
        raw: Vec<u8>,
        mapped: Vec<u8>,
        base: u64,
    }

    impl PeImage {
        fn le(raw: &[u8], offset: usize, width: usize) -> LResult<u64> {
            if width > 8 || offset > raw.len() || width > raw.len() - offset {
                return Err(54);
            }
            let mut result = 0u64;
            for i in 0..width {
                result |= (raw[offset + i] as u64) << (8 * i);
            }
            Ok(result)
        }

        fn from_file(path: &Path) -> LResult<Self> {
            let raw = fs::read(path).map_err(|_| 54)?;
            Self::from_bytes(raw)
        }

        fn from_bytes(raw: Vec<u8>) -> LResult<Self> {
            if Self::le(&raw, 0, 2)? != 0x5a4d {
                return Err(54);
            }
            let pe = Self::le(&raw, 0x3c, 4)? as usize;
            if Self::le(&raw, pe, 4)? != 0x4550 || Self::le(&raw, pe + 4, 2)? != 0x8664 {
                return Err(54);
            }
            let sections = Self::le(&raw, pe + 6, 2)?;
            let optional_size = Self::le(&raw, pe + 20, 2)? as usize;
            if optional_size < 112 || Self::le(&raw, pe + 24, 2)? != 0x20b {
                return Err(54);
            }
            let image_size = Self::le(&raw, pe + 24 + 56, 4)? as usize;
            let headers = Self::le(&raw, pe + 24 + 60, 4)? as usize;
            if image_size == 0 || headers > image_size || headers > raw.len() {
                return Err(54);
            }
            let base = Self::le(&raw, pe + 24 + 24, 8)?;
            if base > u64::MAX - image_size as u64 {
                return Err(54);
            }
            let mut mapped = vec![0u8; image_size];
            mapped[..headers].copy_from_slice(&raw[..headers]);
            for i in 0..sections as usize {
                let entry = pe + 24 + optional_size + i * 40;
                let rva = Self::le(&raw, entry + 12, 4)? as usize;
                let size = Self::le(&raw, entry + 16, 4)? as usize;
                let offset = Self::le(&raw, entry + 20, 4)? as usize;
                if rva > mapped.len()
                    || size > mapped.len() - rva
                    || offset > raw.len()
                    || size > raw.len() - offset
                {
                    return Err(54);
                }
                mapped[rva..rva + size].copy_from_slice(&raw[offset..offset + size]);
            }
            Ok(Self { raw, mapped, base })
        }

        fn sha256_hex(&self) -> String {
            let mut hasher = Sha256::new();
            hasher.update(&self.raw);
            hex_encode(&hasher.finalize())
        }

        fn exports(&self) -> LResult<BTreeSet<String>> {
            let number = |at: usize, width: usize| -> LResult<u64> {
                if width > 8 || at > self.mapped.len() || width > self.mapped.len() - at {
                    return Err(54);
                }
                let mut value = 0u64;
                for i in 0..width {
                    value |= (self.mapped[at + i] as u64) << (8 * i);
                }
                Ok(value)
            };
            let pe = Self::le(&self.raw, 0x3c, 4)? as usize;
            let directory = Self::le(&self.raw, pe + 24 + 112, 4)? as usize;
            if directory == 0 {
                return Ok(BTreeSet::new());
            }
            let count = number(directory + 24, 4)?;
            let names = number(directory + 32, 4)? as usize;
            if count > 16384 {
                return Err(54);
            }
            let mut result = BTreeSet::new();
            for i in 0..count as usize {
                let mut at = number(names + 4 * i, 4)? as usize;
                let mut name = String::new();
                for n in 0..1024 {
                    let c = number(at, 1)? as u8;
                    at += 1;
                    if c == 0 {
                        break;
                    }
                    if n == 1023 {
                        return Err(54);
                    }
                    name.push(c as char);
                }
                if name.is_empty() || !result.insert(name) {
                    return Err(54);
                }
            }
            Ok(result)
        }
    }

    fn hex_encode(bytes: &[u8]) -> String {
        const TABLE: &[u8; 16] = b"0123456789abcdef";
        let mut out = String::with_capacity(bytes.len() * 2);
        for &b in bytes {
            out.push(TABLE[(b >> 4) as usize] as char);
            out.push(TABLE[(b & 0xf) as usize] as char);
        }
        out
    }

    fn sha256_file(path: &Path) -> LResult<String> {
        let mut file = File::open(path).map_err(|_| 76)?;
        let mut hasher = Sha256::new();
        let mut buf = [0u8; 65536];
        loop {
            let n = file.read(&mut buf).map_err(|_| 76)?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }
        Ok(hex_encode(&hasher.finalize()))
    }

    fn sha256_bytes(input: &[u8]) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(input);
        let digest = hasher.finalize();
        let mut out = [0u8; 32];
        out.copy_from_slice(&digest);
        out
    }

    fn random_32() -> LResult<[u8; 32]> {
        let mut out = [0u8; 32];
        #[cfg(target_os = "macos")]
        unsafe {
            arc4random_buf(out.as_mut_ptr() as *mut std::ffi::c_void, out.len());
        }
        #[cfg(windows)]
        unsafe {
            if BCryptGenRandom(
                std::ptr::null_mut(),
                out.as_mut_ptr(),
                out.len() as u32,
                0x0000_0002,
            ) < 0
            {
                return Err(62);
            }
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            let mut f = File::open("/dev/urandom").map_err(|_| 62)?;
            f.read_exact(&mut out).map_err(|_| 62)?;
        }
        Ok(out)
    }

    fn normalize_path(path: &Path) -> PathBuf {
        let mut out = PathBuf::new();
        for comp in path.components() {
            match comp {
                Component::CurDir => {}
                Component::ParentDir => {
                    out.pop();
                }
                other => out.push(other.as_os_str()),
            }
        }
        out
    }

    fn canonical_or_normalized(path: &Path) -> PathBuf {
        fs::canonicalize(path).unwrap_or_else(|_| normalize_path(path))
    }

    fn configured_path(config: &Path, value: &str) -> PathBuf {
        let p = PathBuf::from(value);
        if value.is_empty() || p.is_absolute() {
            return p;
        }
        normalize_path(&config.parent().unwrap_or_else(|| Path::new("")).join(p))
    }

    fn load_layout_paths(root: &Path) -> LResult<BTreeMap<String, String>> {
        let layout = env::var_os("ASTRALIA_LAYOUT")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join("commands/astralia.paths"));
        let mut values = BTreeMap::new();
        if let Ok(text) = fs::read_to_string(&layout) {
            for raw in text.lines() {
                let line = raw.trim_end_matches('\r');
                let Some((k, v)) = line.split_once('=') else {
                    continue;
                };
                let p = Path::new(v);
                if v.is_empty()
                    || p.has_root()
                    || p.components().any(|c| matches!(c, Component::ParentDir))
                {
                    return Err(13);
                }
                values.insert(k.to_string(), v.to_string());
            }
        }
        Ok(values)
    }

    fn path_for<'a>(paths: &'a BTreeMap<String, String>, key: &str, default: &'a str) -> &'a str {
        paths.get(key).map(|s| s.as_str()).unwrap_or(default)
    }

    fn std_string_hash(s: &str) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in s.as_bytes() {
            h ^= *b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    fn launch_directory(root: &Path, paths: &BTreeMap<String, String>, exe: &Path) -> PathBuf {
        let parent = canonical_or_normalized(exe.parent().unwrap_or_else(|| Path::new("")));
        let id = std_string_hash(&parent.to_string_lossy());
        let stem = exe
            .file_stem()
            .and_then(OsStr::to_str)
            .unwrap_or("client");
        root.join(format!("{}/launches", path_for(paths, "output", "target")))
            .join(format!("{stem}-{id}"))
    }

    fn live_root(root: &Path, paths: &BTreeMap<String, String>) -> PathBuf {
        root.join(path_for(paths, "config", "unique")).join("mizuki")
    }

    fn feature_state(root: &Path, paths: &BTreeMap<String, String>, feature: &str) -> PathBuf {
        live_root(root, paths).join(feature).join("private")
    }

    fn prepare_live_layout(root: &Path, paths: &BTreeMap<String, String>) -> LResult<()> {
        for feature in ["menu", "mouse teleport"] {
            fs::create_dir_all(feature_state(root, paths, feature)).map_err(|_| 55)?;
        }
        Ok(())
    }

    struct ExclusiveLock {
        #[cfg(unix)]
        fd: i32,
        #[cfg(windows)]
        handle: *mut std::ffi::c_void,
    }

    impl ExclusiveLock {
        fn acquire(path: &Path, err_code: i32) -> LResult<Self> {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            #[cfg(unix)]
            unsafe {
                use std::ffi::CString;
                use std::os::unix::ffi::OsStrExt;
                let cpath = CString::new(path.as_os_str().as_bytes()).map_err(|_| err_code)?;
                let fd = libc::open(
                    cpath.as_ptr(),
                    libc::O_CREAT | libc::O_RDWR | libc::O_CLOEXEC,
                    0o600,
                );
                if fd < 0 {
                    return Err(err_code);
                }
                if libc::flock(fd, libc::LOCK_EX | libc::LOCK_NB) != 0 {
                    libc::close(fd);
                    return Err(err_code);
                }
                Ok(Self { fd })
            }
            #[cfg(windows)]
            unsafe {
                let w = wide_path(path);
                let handle = CreateFileW(
                    w.as_ptr(),
                    0x8000_0000 | 0x4000_0000,
                    0,
                    std::ptr::null(),
                    4,
                    0x80,
                    std::ptr::null_mut(),
                );
                if handle.is_null() || handle == (-1isize as *mut std::ffi::c_void) {
                    return Err(err_code);
                }
                Ok(Self { handle })
            }
        }
    }

    impl Drop for ExclusiveLock {
        fn drop(&mut self) {
            #[cfg(unix)]
            unsafe {
                if self.fd >= 0 {
                    libc::close(self.fd);
                }
            }
            #[cfg(windows)]
            unsafe {
                if !self.handle.is_null() && self.handle != (-1isize as *mut std::ffi::c_void) {
                    CloseHandle(self.handle);
                }
            }
        }
    }

    fn read_json_file(path: &Path, err_code: i32) -> LResult<Value> {
        let text = fs::read_to_string(path).map_err(|_| err_code)?;
        serde_json::from_str(&text).map_err(|_| err_code)
    }

    fn server_path(root: &Path) -> PathBuf {
        let client = root.join("unique/client-test.json");
        if client.is_file() { client } else { standalone_path(root) }
    }

    fn standalone_path(root: &Path) -> PathBuf {
        ["unique/local.json", "config/local.json"]
            .into_iter()
            .map(|name| root.join(name))
            .find(|path| path.is_file())
            .unwrap_or_else(|| root.join("config/config.json"))
    }

    fn server_settings(path: &Path) -> LResult<Value> {
        let mut value = read_json_file(path, 16)?;
        let base = path.parent().ok_or(16)?;
        let configured = base.join(value["protocol_profile"].as_str().ok_or(16)?);
        let profile = super::settings::profile(base, &configured).map_err(|e| {
            if e.kind() == std::io::ErrorKind::InvalidInput { 18 } else { 17 }
        })?;
        if profile != configured {
            value["protocol_profile"] = Value::String(normalize_path(&profile).to_str().ok_or(17)?.to_owned());
        }
        Ok(value)
    }

    fn check_server(root: &Path) -> LResult<()> {
        let path = standalone_path(root);
        let config = server_settings(&path)?;
        for name in ["game_bind", "sdk_bind"] {
            let addr = config[name].as_str().ok_or(16)?.parse::<SocketAddr>().map_err(|_| 16)?;
            if !addr.ip().is_loopback() || addr.port() == 0 {
                return Err(16);
            }
        }
        let profile = configured_path(&path, config["protocol_profile"].as_str().ok_or(16)?);
        let dir = if profile.is_dir() { &profile } else { profile.parent().ok_or(17)? };
        if !profile.exists() || !dir.join("resources/bootstrap.json").is_file()
            || (profile.is_dir() && !profile.join("wire-profile.json").is_file())
        {
            return Err(17);
        }
        let keys = config["client_keys"].as_array().ok_or(16)?;
        if keys.is_empty() || keys.len() > 16 {
            return Err(16);
        }
        for key in keys {
            if !configured_path(&path, key["path"].as_str().ok_or(16)?).is_file() {
                return Err(19);
            }
        }
        Ok(())
    }

    fn paths_equivalent(a: &Path, b: &Path) -> bool {
        if normalize_path(a) == normalize_path(b) {
            return true;
        }
        match (fs::canonicalize(a), fs::canonicalize(b)) {
            (Ok(ca), Ok(cb)) => ca == cb,
            _ => false,
        }
    }

    fn is_executable_file(path: &Path) -> bool {
        #[cfg(unix)]
        {
            use std::ffi::CString;
            use std::os::unix::ffi::OsStrExt;
            if let Ok(c) = CString::new(path.as_os_str().as_bytes()) {
                return unsafe { libc::access(c.as_ptr(), libc::X_OK) == 0 };
            }
            false
        }
        #[cfg(windows)]
        {
            path.is_file()
        }
    }

    fn installed_clients(game: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for name in ["GenshinImpact", "YuanShen"] {
            let exe = game.join(format!("{name}.exe"));
            let data = game.join(format!("{name}_Data"));
            if exe.is_file() && data.is_dir() {
                out.push(exe);
            }
        }
        out
    }

    fn client_executable(game: &Path, deployed: &Path) -> LResult<PathBuf> {
        let candidates = installed_clients(game);
        if candidates.len() == 1 {
            return Ok(candidates[0].clone());
        }
        if candidates.is_empty() {
            return Err(14);
        }
        if !deployed.as_os_str().is_empty() {
            for exe in &candidates {
                if paths_equivalent(exe, deployed) {
                    return Ok(exe.clone());
                }
            }
        }
        Err(14)
    }

    fn any_game_running() -> LResult<bool> {
        #[cfg(unix)]
        {
            let output = Command::new("/bin/ps")
                .args(["-axo", "comm="])
                .output()
                .map_err(|_| 30)?;
            if !output.status.success() {
                return Err(30);
            }
            let text = String::from_utf8_lossy(&output.stdout);
            Ok(text
                .lines()
                .any(|l| l.contains("GenshinImpact.exe") || l.contains("YuanShen.exe")))
        }
        #[cfg(windows)]
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(0x0000_0002, 0);
            if snapshot.is_null() || snapshot == (-1isize as *mut std::ffi::c_void) {
                return Err(30);
            }
            let mut entry: ProcessEntry32W = std::mem::zeroed();
            entry.dw_size = std::mem::size_of::<ProcessEntry32W>() as u32;
            let mut found = false;
            if Process32FirstW(snapshot, &mut entry) != 0 {
                loop {
                    let len = entry
                        .sz_exe_file
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(entry.sz_exe_file.len());
                    let name = String::from_utf16_lossy(&entry.sz_exe_file[..len]);
                    if name.eq_ignore_ascii_case("GenshinImpact.exe")
                        || name.eq_ignore_ascii_case("YuanShen.exe")
                    {
                        found = true;
                        break;
                    }
                    if Process32NextW(snapshot, &mut entry) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snapshot);
            Ok(found)
        }
    }

    #[cfg(target_os = "macos")]
    fn preloader_guest(pid: i32) -> String {
        unsafe {
            let mut mib = [1i32, 49i32, pid];
            let mut size: usize = 0;
            if libc::sysctl(
                mib.as_mut_ptr(),
                3,
                std::ptr::null_mut(),
                &mut size,
                std::ptr::null_mut(),
                0,
            ) != 0
                || size <= std::mem::size_of::<i32>()
            {
                return String::new();
            }
            let mut bytes = vec![0u8; size];
            if libc::sysctl(
                mib.as_mut_ptr(),
                3,
                bytes.as_mut_ptr() as *mut std::ffi::c_void,
                &mut size,
                std::ptr::null_mut(),
                0,
            ) != 0
                || size <= std::mem::size_of::<i32>()
            {
                return String::new();
            }
            let argc = i32::from_ne_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            if argc < 2 {
                return String::new();
            }
            let mut idx = std::mem::size_of::<i32>();
            while idx < size && bytes[idx] != 0 {
                idx += 1;
            }
            while idx < size && bytes[idx] == 0 {
                idx += 1;
            }
            while idx < size && bytes[idx] != 0 {
                idx += 1;
            }
            if idx >= size {
                return String::new();
            }
            idx += 1;
            let start = idx;
            while idx < size && bytes[idx] != 0 {
                idx += 1;
            }
            String::from_utf8_lossy(&bytes[start..idx]).into_owned()
        }
    }

    #[cfg(target_os = "macos")]
    fn matching_game_process(row: &str, target: &Path, staged_target: &Path) -> Option<u32> {
        let trimmed = row.trim_start();
        let mut parts = trimmed.splitn(3, char::is_whitespace);
        let pid: i32 = parts.next()?.parse().ok()?;
        let state = parts.next()?.trim_start();
        if pid <= 0 || state.starts_with('Z') {
            return None;
        }
        let mut command = parts.next()?.trim().to_string();
        if command.ends_with("/wine64-preloader") {
            command = preloader_guest(pid);
        }
        if command.starts_with("Z:\\") || command.starts_with("z:\\") {
            command = command[2..].replace('\\', "/");
        }
        let executable = PathBuf::from(&command);
        if !executable.is_absolute() {
            return None;
        }
        if normalize_path(&executable) == normalize_path(staged_target)
            || paths_equivalent(&executable, target)
        {
            Some(pid as u32)
        } else {
            None
        }
    }

    fn running_game_processes(target: &Path, staged_target: &Path) -> LResult<Vec<u32>> {
        #[cfg(target_os = "macos")]
        {
            let output = Command::new("/bin/ps")
                .args(["-axww", "-o", "pid=,stat=,comm="])
                .output()
                .map_err(|_| 30)?;
            if !output.status.success() {
                return Err(30);
            }
            let text = String::from_utf8_lossy(&output.stdout);
            let mut running = Vec::new();
            for line in text.lines() {
                if let Some(pid) = matching_game_process(line, target, staged_target) {
                    running.push(pid);
                }
            }
            Ok(running)
        }
        #[cfg(windows)]
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(0x0000_0002, 0);
            if snapshot.is_null() || snapshot == (-1isize as *mut std::ffi::c_void) {
                return Err(30);
            }
            let mut entry: ProcessEntry32W = std::mem::zeroed();
            entry.dw_size = std::mem::size_of::<ProcessEntry32W>() as u32;
            let mut running = Vec::new();
            let expected_name = target
                .file_name()
                .and_then(OsStr::to_str)
                .unwrap_or_default();
            if Process32FirstW(snapshot, &mut entry) != 0 {
                loop {
                    let len = entry
                        .sz_exe_file
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(entry.sz_exe_file.len());
                    let name = String::from_utf16_lossy(&entry.sz_exe_file[..len]);
                    if name.eq_ignore_ascii_case(expected_name) {
                        let pid = entry.th32_process_id;
                        if let Some(p) = process_image_path(pid) {
                            if paths_equivalent(&p, target) || paths_equivalent(&p, staged_target) {
                                running.push(pid);
                            }
                        }
                    }
                    if Process32NextW(snapshot, &mut entry) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snapshot);
            Ok(running)
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            let _ = (target, staged_target);
            Ok(Vec::new())
        }
    }

    fn window_owners() -> LResult<BTreeSet<u32>> {
        #[cfg(target_os = "macos")]
        unsafe {
            let windows = CGWindowListCopyWindowInfo(0, 0);
            if windows.is_null() {
                return Err(31);
            }
            let count = CFArrayGetCount(windows);
            if count == 0 {
                CFRelease(windows);
                return Err(31);
            }
            let mut owners = BTreeSet::new();
            for i in 0..count {
                let entry = CFArrayGetValueAtIndex(windows, i);
                let owner = CFDictionaryGetValue(entry, kCGWindowOwnerPID);
                let layer = CFDictionaryGetValue(entry, kCGWindowLayer);
                let mut pid: i32 = 0;
                let mut level: i32 = 0;
                if !owner.is_null()
                    && !layer.is_null()
                    && CFNumberGetValue(owner, 9, (&mut pid as *mut i32) as *mut std::ffi::c_void)
                        != 0
                    && CFNumberGetValue(
                        layer,
                        9,
                        (&mut level as *mut i32) as *mut std::ffi::c_void,
                    ) != 0
                    && level == 0
                    && pid > 0
                {
                    owners.insert(pid as u32);
                }
            }
            CFRelease(windows);
            if owners.is_empty() {
                return Err(31);
            }
            Ok(owners)
        }
        #[cfg(windows)]
        unsafe {
            unsafe extern "system" fn cb(hwnd: *mut std::ffi::c_void, lparam: isize) -> i32 {
                unsafe {
                    let set = &mut *(lparam as *mut BTreeSet<u32>);
                    let mut pid: u32 = 0;
                    GetWindowThreadProcessId(hwnd, &mut pid);
                    if pid != 0 {
                        set.insert(pid);
                    }
                    1
                }
            }
            let mut owners = BTreeSet::new();
            EnumWindows(cb, (&mut owners as *mut BTreeSet<u32>) as isize);
            Ok(owners)
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            Ok(BTreeSet::new())
        }
    }

    fn process_identity(pid: u32) -> Option<ProcIdentity> {
        #[cfg(target_os = "macos")]
        unsafe {
            let mut buf = [0u8; 136];
            let got = proc_pidinfo(
                pid as i32,
                3,
                0,
                buf.as_mut_ptr() as *mut std::ffi::c_void,
                136,
            );
            if got != 136 {
                return None;
            }
            let uid = u32::from_ne_bytes([buf[20], buf[21], buf[22], buf[23]]);
            let start_sec = u64::from_ne_bytes([
                buf[120], buf[121], buf[122], buf[123], buf[124], buf[125], buf[126], buf[127],
            ]);
            let start_usec = u64::from_ne_bytes([
                buf[128], buf[129], buf[130], buf[131], buf[132], buf[133], buf[134], buf[135],
            ]);
            Some(ProcIdentity {
                uid,
                start_sec,
                start_usec,
            })
        }
        #[cfg(windows)]
        unsafe {
            let handle = OpenProcess(0x1000, 0, pid);
            if handle.is_null() {
                return None;
            }
            let mut create = FileTime::default();
            let mut exit = FileTime::default();
            let mut kernel = FileTime::default();
            let mut user = FileTime::default();
            let ok = GetProcessTimes(handle, &mut create, &mut exit, &mut kernel, &mut user) != 0;
            CloseHandle(handle);
            if !ok {
                return None;
            }
            let ticks = ((create.high as u64) << 32) | (create.low as u64);
            let unix_ticks = ticks.saturating_sub(116_444_736_000_000_000);
            Some(ProcIdentity {
                uid: 0,
                start_sec: unix_ticks / 10_000_000,
                start_usec: (unix_ticks % 10_000_000) / 10,
            })
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            let _ = pid;
            None
        }
    }

    fn process_image_path(pid: u32) -> Option<PathBuf> {
        #[cfg(target_os = "macos")]
        unsafe {
            let mut buf = [0u8; 4096];
            let len = proc_pidpath(
                pid as i32,
                buf.as_mut_ptr() as *mut std::ffi::c_void,
                buf.len() as u32,
            );
            if len <= 0 {
                return None;
            }
            Some(PathBuf::from(
                String::from_utf8_lossy(&buf[..len as usize]).into_owned(),
            ))
        }
        #[cfg(windows)]
        unsafe {
            let handle = OpenProcess(0x1000, 0, pid);
            if handle.is_null() {
                return None;
            }
            let mut buf = [0u16; 32768];
            let mut size = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut size) != 0;
            CloseHandle(handle);
            if !ok || size == 0 {
                return None;
            }
            Some(PathBuf::from(String::from_utf16_lossy(&buf[..size as usize])))
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            fs::read_link(format!("/proc/{pid}/exe")).ok()
        }
    }

    fn process_alive(pid: u32) -> bool {
        #[cfg(unix)]
        unsafe {
            libc::kill(pid as i32, 0) == 0
        }
        #[cfg(windows)]
        unsafe {
            let handle = OpenProcess(0x1000, 0, pid);
            if handle.is_null() {
                return false;
            }
            let mut code: u32 = 0;
            let ok = GetExitCodeProcess(handle, &mut code) != 0 && code == 259;
            CloseHandle(handle);
            ok
        }
    }

    fn current_uid() -> u32 {
        #[cfg(unix)]
        unsafe {
            libc::geteuid()
        }
        #[cfg(windows)]
        {
            0
        }
    }

    fn same_process(pid: u32, original: ProcIdentity) -> bool {
        process_identity(pid) == Some(original)
    }

    fn stop_process(pid: u32, graceful: bool) -> bool {
        #[cfg(unix)]
        unsafe {
            let sig = if graceful { libc::SIGINT } else { libc::SIGTERM };
            if libc::kill(pid as i32, sig) == 0 {
                true
            } else {
                std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
            }
        }
        #[cfg(windows)]
        unsafe {
            let _ = graceful;
            let handle = OpenProcess(0x0001, 0, pid);
            if handle.is_null() {
                return !process_alive(pid);
            }
            let ok = TerminateProcess(handle, 0) != 0;
            CloseHandle(handle);
            ok
        }
    }

    fn clear_stale_game_processes(target: &Path, staged_target: &Path) -> LResult<()> {
        let running = running_game_processes(target, staged_target)?;
        if running.is_empty() {
            return Ok(());
        }
        let owners = window_owners()?;
        let now_sec = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| 33)?
            .as_secs();
        let mut stale = Vec::new();
        for pid in running {
            if owners.contains(&pid) {
                return Err(32);
            }
            let Some(info) = process_identity(pid) else {
                if !process_alive(pid) {
                    continue;
                }
                return Err(33);
            };
            if info.uid != current_uid() {
                return Err(33);
            }
            if now_sec.saturating_sub(info.start_sec) < 180 {
                return Err(33);
            }
            stale.push((pid, info));
        }
        for (pid, info) in stale {
            let current_owners = window_owners()?;
            if !same_process(pid, info) {
                continue;
            }
            if current_owners.contains(&pid) {
                return Err(34);
            }
            if !stop_process(pid, false) {
                return Err(34);
            }
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        while !running_game_processes(target, staged_target)?.is_empty() {
            if Instant::now() >= deadline {
                return Err(34);
            }
            thread::sleep(Duration::from_millis(200));
        }
        Ok(())
    }

    fn sdk_ready(host: &str, port: u16) -> bool {
        let ip: IpAddr = match host.parse() {
            Ok(v) => v,
            Err(_) => return false,
        };
        let addr = SocketAddr::new(ip, port);
        let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(500)) else {
            return false;
        };
        let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
        let _ = stream.set_write_timeout(Some(Duration::from_millis(500)));
        const REQ: &[u8] =
            b"HEAD /query_region_list HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
        const OK: &[u8] = b"HTTP/1.1 200 ";
        if stream.write_all(REQ).is_err() {
            return false;
        }
        let mut status = [0u8; 13];
        stream.read_exact(&mut status).is_ok() && status == OK
    }

    #[cfg(target_os = "macos")]
    fn lsof_output(args: &[&str], allow_empty: bool) -> LResult<String> {
        let mut cmd = Command::new("/usr/sbin/lsof");
        cmd.arg("-nP").args(args);
        let output = cmd.output().map_err(|_| 45)?;
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        let code = output.status.code().unwrap_or(-1);
        if !output.status.success() && !(allow_empty && stdout.is_empty() && code == 1) {
            return Err(45);
        }
        Ok(stdout)
    }

    fn sdk_listener(port: u16) -> LResult<u32> {
        #[cfg(target_os = "macos")]
        {
            let spec = format!("-iTCP:{port}");
            let rows = lsof_output(&[&spec, "-sTCP:LISTEN", "-Fp"], true)?;
            let mut pids = BTreeSet::new();
            for row in rows.lines() {
                if let Some(rest) = row.strip_prefix('p') {
                    if let Ok(pid) = rest.parse::<u32>() {
                        pids.insert(pid);
                    }
                }
            }
            Ok(if pids.len() == 1 {
                *pids.iter().next().unwrap_or(&0)
            } else {
                0
            })
        }
        #[cfg(windows)]
        unsafe {
            let mut pids = BTreeSet::new();
            for (af, is_v6) in [(2u32, false), (23u32, true)] {
                let mut size: u32 = 0;
                GetExtendedTcpTable(std::ptr::null_mut(), &mut size, 0, af, 5, 0);
                if size == 0 {
                    continue;
                }
                let mut buf = vec![0u8; size as usize];
                if GetExtendedTcpTable(
                    buf.as_mut_ptr() as *mut std::ffi::c_void,
                    &mut size,
                    0,
                    af,
                    5,
                    0,
                ) != 0
                {
                    continue;
                }
                if buf.len() < 4 {
                    continue;
                }
                let count = u32::from_ne_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
                let base = buf.as_ptr().add(4);
                if !is_v6 {
                    let row_size = std::mem::size_of::<MibTcpRowOwnerPid>();
                    if 4 + count * row_size <= buf.len() {
                        for i in 0..count {
                            let row = &*(base.add(i * row_size) as *const MibTcpRowOwnerPid);
                            let local_port = u16::from_be(row.dw_local_port as u16);
                            if row.dw_state == 2 && local_port == port {
                                pids.insert(row.dw_owning_pid);
                            }
                        }
                    }
                } else {
                    let row_size = std::mem::size_of::<MibTcp6RowOwnerPid>();
                    if 4 + count * row_size <= buf.len() {
                        for i in 0..count {
                            let row = &*(base.add(i * row_size) as *const MibTcp6RowOwnerPid);
                            let local_port = u16::from_be(row.dw_local_port as u16);
                            if row.dw_state == 2 && local_port == port {
                                pids.insert(row.dw_owning_pid);
                            }
                        }
                    }
                }
            }
            Ok(if pids.len() == 1 {
                *pids.iter().next().unwrap_or(&0)
            } else {
                0
            })
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            let _ = port;
            Ok(0)
        }
    }

    fn running_server_matches(pid: u32, binary: &Path) -> LResult<bool> {
        #[cfg(target_os = "macos")]
        {
            use std::os::unix::fs::MetadataExt;
            let meta = fs::metadata(binary).map_err(|_| 44)?;
            let pid_str = pid.to_string();
            let rows = lsof_output(&["-a", "-p", &pid_str, "-d", "txt", "-FfDi"], false)?;
            let mut device = 0u64;
            for row in rows.lines() {
                if row.starts_with('f') {
                    device = 0;
                }
                if let Some(rest) = row.strip_prefix('D') {
                    if let Ok(d) = u64::from_str_radix(rest.trim_start_matches("0x"), 16) {
                        device = d;
                    }
                }
                if let Some(rest) = row.strip_prefix('i') {
                    if let Ok(ino) = rest.parse::<u64>() {
                        if device == meta.dev() && ino == meta.ino() {
                            return Ok(true);
                        }
                    }
                }
            }
            Ok(false)
        }
        #[cfg(not(target_os = "macos"))]
        {
            Ok(process_image_path(pid).is_some_and(|p| paths_equivalent(&p, binary)))
        }
    }

    fn walk_files(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                walk_files(&p, out);
            } else if p.is_file() {
                out.push(p);
            }
        }
    }

    fn server_runtime_inputs(config_path: &Path, config: &Value) -> LResult<Value> {
        let mut files = Map::new();
        let mut add = |path: &Path| -> LResult<()> {
            if path.is_file() {
                let key = canonical_or_normalized(path).to_string_lossy().into_owned();
                files.insert(key, Value::String(sha256_file(path)?));
            }
            Ok(())
        };
        add(config_path)?;
        let parent = config_path.parent().unwrap_or_else(|| Path::new(""));
        for key in ["protocol_catalog", "local_beyond_archives"] {
            if let Some(rel) = config.get(key).and_then(Value::as_str) {
                add(&parent.join(rel))?;
            }
        }
        if let Some(rel) = config.get("protocol_profile").and_then(Value::as_str) {
            let profile = parent.join(rel);
            let dir = if profile.is_dir() {
                profile.clone()
            } else {
                profile.parent().unwrap_or_else(|| Path::new("")).to_path_buf()
            };
            if profile.is_dir() {
                add(&dir.join("wire-profile.json"))?;
            } else {
                add(&profile)?;
            }
            add(&dir.join("packet-catalog.json"))?;
            add(&dir.join("manifest.json"))?;
            add(&dir.join("world-placements.json"))?;
            for name in ["resources", "lua-shells"] {
                let tree = dir.join(name);
                if !tree.is_dir() {
                    continue;
                }
                let mut tree_files = Vec::new();
                walk_files(&tree, &mut tree_files);
                for f in tree_files {
                    if f.file_name() != Some(OsStr::new(".DS_Store")) {
                        add(&f)?;
                    }
                }
            }
        }
        Ok(json!({
            "files": Value::Object(files)
        }))
    }

    fn server_build_record(
        pid: u32,
        info: ProcIdentity,
        digest: &str,
        runtime_inputs: &Value,
    ) -> Value {
        json!({
            "pid": pid,
            "started_seconds": info.start_sec,
            "started_microseconds": info.start_usec,
            "sha256": digest,
            "runtime_inputs": runtime_inputs
        })
    }

    fn save_json_atomic(record: &Path, value: &Value, err_code: i32) -> LResult<()> {
        if let Some(parent) = record.parent() {
            fs::create_dir_all(parent).map_err(|_| err_code)?;
        }
        let temp = PathBuf::from(format!("{}.{}", record.display(), std::process::id()));
        let mut text = serde_json::to_string(value).map_err(|_| err_code)?;
        text.push('\n');
        fs::write(&temp, text).map_err(|_| err_code)?;
        #[cfg(windows)]
        let _ = fs::remove_file(record);
        fs::rename(&temp, record).map_err(|_| {
            let _ = fs::remove_file(&temp);
            err_code
        })
    }

    fn file_mtime_nanos(path: &Path) -> i64 {
        fs::metadata(path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_nanos() as i64)
            .unwrap_or(0)
    }

    fn server_inputs(root: &Path, paths: &BTreeMap<String, String>) -> Value {
        let mut inputs = Map::new();
        let mut add = |path: &Path| {
            if path.is_file() {
                if let Ok(rel) = path.strip_prefix(root) {
                    let key = rel.to_string_lossy().replace('\\', "/");
                    inputs.insert(key, Value::from(file_mtime_nanos(path)));
                }
            }
        };
        let server_src = path_for(paths, "serverSource", "server");
        let cargo_cfg = path_for(paths, "cargoConfig", ".cargo");
        let driver = path_for(paths, "driver", "commands/src");
        let profiles = path_for(paths, "profiles", "update");
        for name in [
            format!("{server_src}/Cargo.toml"),
            format!("{server_src}/Cargo.lock"),
            format!("{server_src}/rust-toolchain.toml"),
            format!("{cargo_cfg}/config.toml"),
            format!("{cargo_cfg}/config"),
            format!("{driver}/astralia_build.hpp"),
        ] {
            add(&root.join(name));
        }
        if let Ok(crates) = fs::read_dir(root.join(server_src)) {
            for entry in crates.flatten() {
                let cp = entry.path();
                if !cp.join("Cargo.toml").is_file() {
                    continue;
                }
                add(&cp.join("Cargo.toml"));
                add(&cp.join("build.rs"));
                let src = cp.join("src");
                if src.is_dir() {
                    let mut files = Vec::new();
                    walk_files(&src, &mut files);
                    for f in files {
                        if f.file_name() != Some(OsStr::new(".DS_Store")) {
                            add(&f);
                        }
                    }
                }
            }
        }
        if let Ok(entries) = fs::read_dir(root.join(profiles).join("lua")) {
            for file in entries.flatten() {
                if file.path().extension() == Some(OsStr::new("luac")) {
                    add(&file.path());
                }
            }
        }
        Value::Object(inputs)
    }

    fn run_cargo(
        root: &Path,
        arguments: &[&str],
        environment: &[(&str, &str)],
    ) -> LResult<()> {
        let target = root.join("target");
        let mut cmd = Command::new("cargo");
        cmd.current_dir(root.join("server"))
            .args(arguments)
            .arg("--target-dir")
            .arg(&target)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        for (k, v) in environment {
            cmd.env(k, v);
        }
        let status = cmd.status().map_err(|_| 41)?;
        if !status.success() {
            return Err(41);
        }
        Ok(())
    }

    fn prune_target(root: &Path, include_release: bool) -> LResult<()> {
        let target = root.join("target");
        if fs::symlink_metadata(&target)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
        {
            return Err(40);
        }
        for profile in ["dev", "release"] {
            if !include_release && profile == "release" {
                continue;
            }
            let dir = target.join(if profile == "dev" { "debug" } else { "release" });
            if fs::symlink_metadata(&dir)
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false)
            {
                return Err(40);
            }
            if !dir.is_dir() {
                continue;
            }
            run_cargo(
                root,
                &[
                    "clean",
                    "--locked",
                    "--profile",
                    profile,
                    "--config",
                    "build.build-dir=\"target\"",
                ],
                &[],
            )?;
        }
        Ok(())
    }

    fn server_exe_name() -> &'static str {
        #[cfg(windows)]
        {
            "astralia-server.exe"
        }
        #[cfg(not(windows))]
        {
            "astralia-server"
        }
    }

    fn create_temp_dir(parent: &Path, prefix: &str) -> LResult<PathBuf> {
        fs::create_dir_all(parent).map_err(|_| 42)?;
        let base = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        for i in 0..100u128 {
            let dir = parent.join(format!("{prefix}{}", base.wrapping_add(i)));
            if fs::create_dir(&dir).is_ok() {
                return Ok(dir);
            }
        }
        Err(42)
    }

    fn build_local_server(
        root: &Path,
        paths: &BTreeMap<String, String>,
        force: bool,
    ) -> LResult<()> {
        let exe = server_exe_name();
        let binary = root.join("target/local-server").join(exe);
        let artifact = root.join("target/debug").join(exe);
        let stamp = root.join("target/staging-dev-server-inputs.json");
        let inputs = server_inputs(root, paths);
        if !force
            && is_executable_file(&binary)
            && read_json_file(&stamp, 42).ok().as_ref() == Some(&inputs)
        {
            return Ok(());
        }
        let work = create_temp_dir(
            &root.join(path_for(paths, "output", "target")),
            ".server-build-",
        )?;
        let work_str = work.to_string_lossy().into_owned();
        let build_result = run_cargo(
            root,
            &["build", "--locked", "-p", "astralia-server", "--bin", "astralia-server"],
            &[
                ("CARGO_BUILD_BUILD_DIR", &work_str),
                ("CARGO_INCREMENTAL", "0"),
                ("RUSTC_WRAPPER", ""),
                ("RUSTC_WORKSPACE_WRAPPER", ""),
                ("CCACHE_DISABLE", "1"),
            ],
        );
        let _ = fs::remove_dir_all(&work);
        build_result?;
        if !is_executable_file(&artifact) {
            return Err(42);
        }
        if inputs != server_inputs(root, paths) {
            return Err(42);
        }
        if let Some(parent) = binary.parent() {
            fs::create_dir_all(parent).map_err(|_| 43)?;
        }
        let temp = PathBuf::from(format!("{}.{}", binary.display(), std::process::id()));
        let _ = fs::remove_file(&temp);
        if fs::hard_link(&artifact, &temp).is_err() {
            fs::copy(&artifact, &temp).map_err(|_| 43)?;
        }
        #[cfg(windows)]
        let _ = fs::remove_file(&binary);
        if fs::rename(&temp, &binary).is_err() {
            let _ = fs::remove_file(&temp);
            return Err(43);
        }
        save_json_atomic(&stamp, &inputs, 43)
    }

    fn available_sdk_port(host: &str, port: u16) -> LResult<Option<u16>> {
        let ip = if host == "::1" {
            IpAddr::V6(Ipv6Addr::LOCALHOST)
        } else {
            IpAddr::V4(Ipv4Addr::LOCALHOST)
        };
        match TcpListener::bind(SocketAddr::new(ip, port)) {
            Ok(listener) => {
                let bound = listener.local_addr().map_err(|_| 47)?.port();
                Ok(Some(bound))
            }
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => Ok(None),
            Err(_) => Err(47),
        }
    }

    fn parse_valid_port(s: &str) -> Option<u16> {
        if s.is_empty() || s.len() > 5 || !s.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let p: u16 = s.parse().ok()?;
        if p == 0 { None } else { Some(p) }
    }

    fn ensure_server(
        root: &Path,
        paths: &BTreeMap<String, String>,
        preferred_dispatch: &str,
    ) -> LResult<String> {
        let config_path = server_path(root);
        let server = server_settings(&config_path)?;
        let bind = server.get("sdk_bind").and_then(Value::as_str).ok_or(16)?;
        if preferred_dispatch != format!("http://{bind}") {
            return Err(16);
        }
        let (raw_host, raw_port) = bind.rsplit_once(':').ok_or(16)?;
        let host = if raw_host == "[::1]" { "::1" } else { raw_host };
        if host != "127.0.0.1" && host != "::1" {
            return Err(16);
        }
        let preferred_port = parse_valid_port(raw_port).ok_or(16)?;
        let exe = server_exe_name();
        let binary = root.join("target/local-server").join(exe);
        let record_path = root.join("target/staging-server-build.json");
        build_local_server(root, paths, false)?;
        if !is_executable_file(&binary) {
            return Err(44);
        }
        let record = read_json_file(&record_path, 44).unwrap_or(Value::Null);
        let digest = sha256_file(&binary)?;
        let runtime_inputs = server_runtime_inputs(&config_path, &server)?;
        let dispatch_prefix = &preferred_dispatch[..preferred_dispatch.rfind(':').ok_or(16)? + 1];
        let recorded_port = record
            .get("sdk_port")
            .and_then(Value::as_str)
            .and_then(parse_valid_port)
            .unwrap_or(preferred_port);

        for candidate in [recorded_port, preferred_port] {
            let pid = sdk_listener(candidate)?;
            if pid == 0 {
                continue;
            }
            let Some(info) = process_identity(pid) else {
                continue;
            };
            if info.uid != current_uid() {
                continue;
            }
            let Some(proc_path) = process_image_path(pid) else {
                continue;
            };
            let matches_bin = paths_equivalent(&proc_path, &binary)
                || paths_equivalent(&proc_path, &root.join("target/release").join(exe));
            if !matches_bin {
                continue;
            }
            let mut current_record = server_build_record(pid, info, &digest, &runtime_inputs);
            if record.get("sdk_port").is_some() {
                if let Some(obj) = current_record.as_object_mut() {
                    obj.insert("sdk_port".to_string(), Value::String(candidate.to_string()));
                }
            }
            let restore_preferred = candidate != preferred_port
                && available_sdk_port(host, preferred_port)?.is_some();
            if !restore_preferred
                && record == current_record
                && running_server_matches(pid, &binary)?
                && sdk_ready(host, candidate)
            {
                return Ok(format!("{dispatch_prefix}{candidate}"));
            }
            if same_process(pid, info) && !stop_process(pid, true) {
                return Err(46);
            }
            let deadline = Instant::now() + Duration::from_secs(30);
            while same_process(pid, info) {
                if Instant::now() >= deadline {
                    return Err(46);
                }
                thread::sleep(Duration::from_millis(200));
            }
            break;
        }

        for _ in 0..5 {
            let port = match available_sdk_port(host, preferred_port)? {
                Some(p) => p,
                None => match available_sdk_port(host, 0)? {
                    Some(p) => p,
                    None => continue,
                },
            };
            let dispatch = format!("{dispatch_prefix}{port}");
            let mut temp_config: Option<PathBuf> = None;
            let launch_config = if dispatch != preferred_dispatch {
                let p = config_path.parent().unwrap_or_else(|| Path::new("")).join(format!(
                    "staging-server-config.{}.{}",
                    std::process::id(),
                    port
                ));
                let mut settings = server.clone();
                if let Some(obj) = settings.as_object_mut() {
                    obj.insert(
                        "sdk_bind".to_string(),
                        Value::String(dispatch.trim_start_matches("http://").to_string()),
                    );
                }
                let mut text = serde_json::to_string(&settings).map_err(|_| 47)?;
                text.push('\n');
                fs::write(&p, text).map_err(|_| 47)?;
                temp_config = Some(p.clone());
                p
            } else {
                config_path.clone()
            };

            let mut cmd = Command::new(&binary);
            cmd.current_dir(root)
                .arg("--config")
                .arg(&launch_config)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            #[cfg(unix)]
            {
                use std::os::unix::process::CommandExt;
                unsafe {
                    cmd.pre_exec(|| {
                        if libc::setsid() < 0 {
                            return Err(std::io::Error::last_os_error());
                        }
                        Ok(())
                    });
                }
            }
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x0000_0008 | 0x0000_0200);
            }
            let mut child = cmd.spawn().map_err(|_| {
                if let Some(ref tp) = temp_config {
                    let _ = fs::remove_file(tp);
                }
                48
            })?;
            let pid = child.id();
            let mut retry_port = false;
            for _ in 0..150 {
                if let Ok(Some(_)) = child.try_wait() {
                    if available_sdk_port(host, port)?.is_none() {
                        retry_port = true;
                        break;
                    }
                    if let Some(ref tp) = temp_config {
                        let _ = fs::remove_file(tp);
                    }
                    return Err(48);
                }
                if sdk_ready(host, port) && sdk_listener(port)? == pid {
                    let info = process_identity(pid).ok_or(48)?;
                    let latest = server_settings(&config_path)?;
                    if runtime_inputs != server_runtime_inputs(&config_path, &latest)? {
                        if let Some(ref tp) = temp_config {
                            let _ = fs::remove_file(tp);
                        }
                        return Err(48);
                    }
                    let mut current_record =
                        server_build_record(pid, info, &digest, &runtime_inputs);
                    if let Some(obj) = current_record.as_object_mut() {
                        obj.insert("sdk_port".to_string(), Value::String(port.to_string()));
                    }
                    save_json_atomic(&record_path, &current_record, 43)?;
                    if let Some(ref tp) = temp_config {
                        let _ = fs::remove_file(tp);
                    }
                    return Ok(dispatch);
                }
                thread::sleep(Duration::from_millis(200));
            }
            if let Some(ref tp) = temp_config {
                let _ = fs::remove_file(tp);
            }
            if !retry_port {
                return Err(48);
            }
        }
        Err(48)
    }

    pub(crate) fn ensure_local_deployment(
        root: &Path,
        exe: &Path,
        plugin: &Path,
        receipt: &Value,
        repair: bool,
    ) -> LResult<()> {
        ensure_local_deployment_with(root, exe, plugin, receipt, repair, any_game_running)
    }

    fn ensure_local_deployment_with<F: Fn() -> LResult<bool>>(
        root: &Path,
        exe: &Path,
        plugin: &Path,
        receipt: &Value,
        repair: bool,
        game_running: F,
    ) -> LResult<()> {
        let adapter = root.join("target/host-tools/client-adapter.dll");
        let original = plugin
            .parent()
            .unwrap_or_else(|| Path::new(""))
            .join("Astrolabe_orig.dll");
        let key = canonical_or_normalized(plugin.parent().unwrap_or_else(|| Path::new("")))
            .join(plugin.file_name().unwrap_or_default())
            .to_string_lossy()
            .into_owned();
        let records = receipt.get("installations").and_then(Value::as_object).ok_or(21)?;
        let local = receipt.get("installed_sha256").and_then(Value::as_str).ok_or(21)?;
        let stock = receipt.get("before_sha256").and_then(Value::as_str).ok_or(21)?;
        let digest = |path: &Path| -> LResult<String> {
            match fs::symlink_metadata(path) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
                Err(_) => Err(20),
                Ok(meta) => {
                    if !meta.file_type().is_file() {
                        return Err(20);
                    }
                    sha256_file(path)
                }
            }
        };
        let entry = records.get(&key).ok_or(21)?;
        if local.len() != 64
            || stock.len() != 64
            || entry.get("installed_sha256").and_then(Value::as_str) != Some(local)
            || entry.get("before_sha256").and_then(Value::as_str) != Some(stock)
            || entry.get("exe_sha256").and_then(Value::as_str) != Some(sha256_file(exe)?.as_str())
            || digest(&adapter)? != local
        {
            return Err(21);
        }
        let current = digest(plugin)?;
        let saved = digest(&original)?;
        if current == local && saved == stock {
            return Ok(());
        }
        if (!current.is_empty() && current != stock)
            || (!saved.is_empty() && saved != stock)
            || (saved.is_empty() && current != stock)
        {
            return Err(22);
        }
        if !repair {
            return Err(23);
        }
        if root.join("unique/official-swap.json").exists() || game_running()? {
            return Err(24);
        }
        let place = |source: &Path, target: &Path, before: &str, expected: &str| -> LResult<()> {
            let temp = PathBuf::from(format!("{}.restore-{}", target.display(), std::process::id()));
            fs::copy(source, &temp).map_err(|_| 25)?;
            let check = (|| -> LResult<()> {
                if digest(&temp)? != expected || digest(target)? != before {
                    return Err(25);
                }
                #[cfg(windows)]
                let _ = fs::remove_file(target);
                fs::rename(&temp, target).map_err(|_| 25)?;
                Ok(())
            })();
            if check.is_err() {
                let _ = fs::remove_file(&temp);
            }
            check
        };
        if saved.is_empty() {
            place(plugin, &original, &saved, stock)?;
        }
        place(&adapter, plugin, &current, local)?;
        if digest(plugin)? != local || digest(&original)? != stock {
            return Err(25);
        }
        Ok(())
    }

    fn private_directory(name: &OsStr) -> bool {
        name.to_str()
            .is_some_and(|s| s.eq_ignore_ascii_case("SDKCaches"))
    }

    pub(crate) fn prepare_private_directory(
        source: &Path,
        local: &Path,
        check_only: bool,
    ) -> LResult<()> {
        match fs::symlink_metadata(local) {
            Ok(meta) => {
                if meta.file_type().is_dir() {
                    return Ok(());
                }
                if !meta.file_type().is_symlink() {
                    return Err(50);
                }
                let target = fs::read_link(local).map_err(|_| 50)?;
                if target != source {
                    #[cfg(not(windows))]
                    return Err(50);
                    #[cfg(windows)]
                    if !target.is_absolute()
                        || fs::canonicalize(&target).map_err(|_| 50)?
                            != fs::canonicalize(source).map_err(|_| 50)?
                    {
                        return Err(50);
                    }
                }
                if check_only {
                    return Ok(());
                }
                #[cfg(windows)]
                fs::remove_dir(local).map_err(|_| 50)?;
                #[cfg(not(windows))]
                fs::remove_file(local).map_err(|_| 50)?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(50),
        }
        if !check_only {
            fs::create_dir(local).map_err(|_| 50)?;
        }
        Ok(())
    }

    fn cacheable_asset(name: &str) -> bool {
        matches!(
            name,
            "globalgamemanagers.assets"
                | "globalgamemanagers.assets.resS"
                | "resources.assets"
                | "resources.assets.resS"
        )
    }

    #[cfg(target_os = "macos")]
    fn cached_read_path(source: &Path, launch: &Path) -> PathBuf {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::MetadataExt;
        let Some(name) = source.file_name().and_then(OsStr::to_str) else {
            return source.to_path_buf();
        };
        if !cacheable_asset(name) {
            return source.to_path_buf();
        }
        if env::var("ASTRALIA_ASSET_CACHE").ok().as_deref() == Some("0") {
            return source.to_path_buf();
        }
        let Ok(origin) = fs::metadata(source) else {
            return source.to_path_buf();
        };
        let Ok(local) = fs::metadata(launch) else {
            return source.to_path_buf();
        };
        if !origin.is_file() || origin.dev() == local.dev() {
            return source.to_path_buf();
        }
        let identity = |m: &fs::Metadata| -> String {
            format!(
                "{}:{}:{}:{}:{}:{}:{}",
                m.dev(),
                m.ino(),
                m.size(),
                m.mtime(),
                m.mtime_nsec(),
                m.ctime(),
                m.ctime_nsec()
            )
        };
        let dir = launch.join(".astralia-read-cache");
        let result = dir.join(name);
        let stamp = identity(&origin);
        let attr = b"astralia.source-identity\0";
        if let Ok(c_res) = CString::new(result.as_os_str().as_bytes()) {
            let mut stored = [0u8; 256];
            let bytes = unsafe {
                libc::getxattr(
                    c_res.as_ptr(),
                    attr.as_ptr() as *const std::ffi::c_char,
                    stored.as_mut_ptr() as *mut std::ffi::c_void,
                    stored.len(),
                    0,
                    1,
                )
            };
            if bytes > 0 && &stored[..bytes as usize] == stamp.as_bytes() {
                if let Ok(existing) = fs::symlink_metadata(&result) {
                    if existing.file_type().is_file()
                        && existing.size() == origin.size()
                        && (existing.mode() & 0o222) == 0
                    {
                        return result;
                    }
                }
            }
        }
        if fs::create_dir_all(&dir).is_err()
            || !fs::symlink_metadata(&dir)
                .map(|m| m.file_type().is_dir())
                .unwrap_or(false)
        {
            return source.to_path_buf();
        }
        let temp = dir.join(format!(".copy.{}", std::process::id()));
        let Ok(c_temp) = CString::new(temp.as_os_str().as_bytes()) else {
            return source.to_path_buf();
        };
        let Ok(c_src) = CString::new(source.as_os_str().as_bytes()) else {
            return source.to_path_buf();
        };
        let Ok(c_res) = CString::new(result.as_os_str().as_bytes()) else {
            return source.to_path_buf();
        };
        unsafe {
            let out_fd = libc::open(
                c_temp.as_ptr(),
                libc::O_CREAT | libc::O_EXCL | libc::O_RDWR | libc::O_CLOEXEC,
                0o600,
            );
            if out_fd < 0 {
                return source.to_path_buf();
            }
            let in_fd = libc::open(c_src.as_ptr(), libc::O_RDONLY | libc::O_CLOEXEC);
            let mut ok = in_fd >= 0 && fcopyfile(in_fd, out_fd, std::ptr::null_mut(), 0x8) == 0;
            if ok {
                if let (Ok(copied), Ok(current)) = (fs::metadata(&temp), fs::metadata(source)) {
                    ok = copied.size() == origin.size()
                        && identity(&current) == stamp
                        && libc::fsetxattr(
                            out_fd,
                            attr.as_ptr() as *const std::ffi::c_char,
                            stamp.as_ptr() as *const std::ffi::c_void,
                            stamp.len(),
                            0,
                            0,
                        ) == 0
                        && libc::fchmod(out_fd, 0o444) == 0;
                } else {
                    ok = false;
                }
            }
            if in_fd >= 0 {
                libc::close(in_fd);
            }
            let closed = libc::close(out_fd) == 0;
            if ok && closed && libc::rename(c_temp.as_ptr(), c_res.as_ptr()) == 0 {
                return result;
            }
            libc::unlink(c_temp.as_ptr());
        }
        source.to_path_buf()
    }

    #[cfg(not(target_os = "macos"))]
    fn cached_read_path(source: &Path, _launch: &Path) -> PathBuf {
        source.to_path_buf()
    }

    fn refresh_staged_link(
        original: &Path,
        selected: &Path,
        link: &Path,
        launch: &Path,
    ) -> LResult<()> {
        let Ok(meta) = fs::symlink_metadata(link) else {
            return Ok(());
        };
        if !meta.file_type().is_symlink() {
            return Ok(());
        }
        let Ok(old) = fs::read_link(link) else {
            return Ok(());
        };
        let cache_candidate = launch
            .join(".astralia-read-cache")
            .join(original.file_name().unwrap_or_default());
        if old == selected || (old != original && old != cache_candidate) {
            return Ok(());
        }
        let next = PathBuf::from(format!("{}.swap.{}", link.display(), std::process::id()));
        create_link(selected, &next, 52)?;
        #[cfg(windows)]
        let _ = fs::remove_file(link);
        if fs::rename(&next, link).is_err() {
            let _ = fs::remove_file(&next);
            return Err(52);
        }
        Ok(())
    }

    fn create_link(target: &Path, link: &Path, err_code: i32) -> LResult<()> {
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(target, link).map_err(|_| err_code)
        }
        #[cfg(windows)]
        {
            if target.is_dir() {
                if std::os::windows::fs::symlink_dir(target, link).is_ok() {
                    return Ok(());
                }
                let status = Command::new("cmd")
                    .args(["/d", "/c", "mklink", "/J"])
                    .arg(link)
                    .arg(target)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
                if status.is_ok_and(|s| s.success()) {
                    return Ok(());
                }
                return Err(err_code);
            } else {
                if std::os::windows::fs::symlink_file(target, link).is_ok() {
                    return Ok(());
                }
                if fs::hard_link(target, link).is_ok() {
                    return Ok(());
                }
                fs::copy(target, link).map(|_| ()).map_err(|_| err_code)
            }
        }
    }

    fn link_entry(target: &Path, link: &Path, err_code: i32) -> LResult<()> {
        match fs::symlink_metadata(link) {
            Ok(meta) => {
                if meta.file_type().is_symlink() {
                    if fs::read_link(link).ok().as_deref() == Some(target) {
                        return Ok(());
                    }
                    if meta.is_dir() {
                        let _ = fs::remove_dir(link);
                    } else {
                        let _ = fs::remove_file(link);
                    }
                } else {
                    #[cfg(windows)]
                    {
                        if meta.is_file() && target.is_file() {
                            if paths_equivalent(link, target) {
                                return Ok(());
                            }
                            fs::copy(target, link).map(|_| ()).map_err(|_| err_code)?;
                            return Ok(());
                        }
                    }
                    return Err(err_code);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(err_code),
        }
        create_link(target, link, err_code)
    }

    #[cfg(target_os = "macos")]
    fn configure_wine(wine: &Path, prefix: &Path) {
        unsafe {
            env::set_var("WINEPREFIX", prefix);
            env::set_var("WINELOADER", wine);
            if let Some(parent) = wine.parent() {
                env::set_var("WINESERVER", parent.join("wineserver"));
            }
            env::set_var("WINEDLLOVERRIDES", "");
            env::set_var("WINEDEBUG", "-all");
            env::set_var("WINEESYNC", "1");
            env::set_var("WINEMSYNC", "0");
            env::set_var("WINE_ENABLE_TIMEOUT_FIX", "1");
        }
    }

    #[cfg(target_os = "macos")]
    fn start_wine_warmup(wine: &Path, prefix: &Path) -> LResult<()> {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        let wineserver = wine
            .parent()
            .unwrap_or_else(|| Path::new(""))
            .join("wineserver");
        if !is_executable_file(&wineserver) {
            return Err(70);
        }
        let mut ready = [0i32; 2];
        if unsafe { libc::pipe(ready.as_mut_ptr()) } != 0 {
            return Err(70);
        }
        let helper = unsafe { libc::fork() };
        if helper != 0 {
            unsafe {
                libc::close(ready[1]);
                libc::close(ready[0]);
            }
            return if helper > 0 { Ok(()) } else { Err(70) };
        }
        unsafe {
            libc::close(ready[0]);
            if libc::setsid() < 0 {
                libc::_exit(126);
            }
            redirect_detached_io();
            configure_wine(wine, prefix);
            let pid = libc::fork();
            if pid < 0 {
                libc::_exit(126);
            }
            if pid == 0 {
                libc::close(ready[1]);
                let c_ws = CString::new(wineserver.as_os_str().as_bytes()).unwrap_or_default();
                let arg = CString::new("-p300").unwrap_or_default();
                libc::execl(c_ws.as_ptr(), c_ws.as_ptr(), arg.as_ptr(), std::ptr::null::<std::ffi::c_char>());
                libc::_exit(127);
            }
            let mut status = 0i32;
            loop {
                let w = libc::waitpid(pid, &mut status, 0);
                if w >= 0 || std::io::Error::last_os_error().raw_os_error() != Some(libc::EINTR) {
                    if w != pid || !libc::WIFEXITED(status) {
                        libc::close(ready[1]);
                        libc::_exit(126);
                    }
                    break;
                }
            }
            libc::close(ready[1]);
            let code = libc::WEXITSTATUS(status);
            if code == 2 {
                libc::_exit(0);
            }
            if code != 0 {
                libc::_exit(code);
            }
            let c_wine = CString::new(wine.as_os_str().as_bytes()).unwrap_or_default();
            let a1 = CString::new("C:\\windows\\system32\\cmd.exe").unwrap_or_default();
            let a2 = CString::new("/d").unwrap_or_default();
            let a3 = CString::new("/c").unwrap_or_default();
            let a4 = CString::new("exit 0").unwrap_or_default();
            libc::execl(
                c_wine.as_ptr(),
                c_wine.as_ptr(),
                a1.as_ptr(),
                a2.as_ptr(),
                a3.as_ptr(),
                a4.as_ptr(),
                std::ptr::null::<std::ffi::c_char>(),
            );
            libc::_exit(127);
        }
    }

    #[cfg(target_os = "macos")]
    unsafe fn redirect_detached_io() {
        unsafe {
            let fd = libc::open(c"/dev/null".as_ptr(), libc::O_RDWR);
            if fd < 0 {
                libc::_exit(126);
            }
            for stream in [libc::STDIN_FILENO, libc::STDOUT_FILENO, libc::STDERR_FILENO] {
                if libc::dup2(fd, stream) < 0 {
                    libc::_exit(126);
                }
            }
            if fd > libc::STDERR_FILENO {
                libc::close(fd);
            }
        }
    }

    fn mark_local_bags_read(root: &Path, wine: Option<&Path>, name: &str) -> LResult<()> {
        let config_path = server_path(root);
        let config = read_json_file(&config_path, 60)?;
        let db_rel = config.get("database").and_then(Value::as_str).ok_or(60)?;
        let database = configured_path(&config_path, db_rel);
        let conn = Connection::open_with_flags(&database, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|_| 60)?;
        let mut stmt = conn.prepare("SELECT player FROM players").map_err(|_| 60)?;
        let rows = stmt
            .query_map([], |row| row.get::<_, i64>(0))
            .map_err(|_| 60)?;
        let mut players = Vec::new();
        for r in rows {
            players.push(r.map_err(|_| 60)?.to_string());
        }
        if players.is_empty() {
            return Ok(());
        }
        let helper = root.join("target/host-tools/astralia-bag-read-prefs.exe");
        let client_flag = if name == "YuanShen" { "--cn" } else { "--os" };
        let mut cmd = if let Some(wine_path) = wine {
            let mut win_helper = format!("Z:{}", helper.to_string_lossy());
            win_helper = win_helper.replace('/', "\\");
            let mut c = Command::new(wine_path);
            c.arg(win_helper).arg("--apply").arg(client_flag);
            c
        } else {
            let mut c = Command::new(&helper);
            c.arg("--apply").arg(client_flag);
            c
        };
        for p in &players {
            cmd.arg(p);
        }
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let status = cmd.status().map_err(|_| 61)?;
        if !status.success() {
            return Err(61);
        }
        Ok(())
    }

    pub(crate) fn local_session(db_path: &Path, selected: u32) -> LResult<String> {
        let token = hex_encode(&random_32()?);
        let conn = Connection::open_with_flags(db_path, OpenFlags::SQLITE_OPEN_READ_WRITE)
            .map_err(|_| 62)?;
        let _ = conn.busy_timeout(Duration::from_millis(5000));
        conn.execute_batch("BEGIN IMMEDIATE").map_err(|_| 63)?;
        let res = (|| -> LResult<(u32, u32)> {
            let (player, combo_id) = {
                let mut stmt = conn
                    .prepare(
                        "SELECT player,combo_id FROM credentials WHERE ?1=0 OR player=?1 LIMIT 2",
                    )
                    .map_err(|_| 64)?;
                let mut rows = stmt.query([selected]).map_err(|_| 64)?;
                let row = rows.next().map_err(|_| 64)?.ok_or(64)?;
                let player: u32 = row.get(0).map_err(|_| 64)?;
                let combo_id: u32 = row.get(1).map_err(|_| 64)?;
                if player == 0 || combo_id == 0 || rows.next().map_err(|_| 64)?.is_some() {
                    return Err(64);
                }
                (player, combo_id)
            };
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|_| 65)?
                .as_secs() as i64;
            let sha = sha256_bytes(token.as_bytes());
            let changed_acc = conn
                .execute(
                    "UPDATE accounts SET token_digest=?1,expires=?2 WHERE player=?3",
                    rusqlite::params![&sha[..], now + LOCAL_GAME_LIFETIME, player as i64],
                )
                .map_err(|_| 64)?;
            if changed_acc != 1 {
                return Err(65);
            }
            let changed_cred = conn
                .execute(
                    "UPDATE credentials SET sdk_digest=?1,sdk_expires=?2 WHERE player=?3",
                    rusqlite::params![&sha[..], now + LOCAL_SDK_LIFETIME, player as i64],
                )
                .map_err(|_| 64)?;
            if changed_cred != 1 {
                return Err(65);
            }
            conn.execute_batch("COMMIT").map_err(|_| 65)?;
            Ok((player, combo_id))
        })();
        let (player, combo_id) = match res {
            Ok(p) => p,
            Err(e) => {
                let _ = conn.execute_batch("ROLLBACK");
                return Err(e);
            }
        };
        Ok(json!({
            "retcode": 0,
            "message": "OK",
            "data": {
                "account_type": 1,
                "heartbeat": false,
                "combo_id": combo_id.to_string(),
                "combo_token": token,
                "open_id": player.to_string(),
                "data": "{\"guest\":false}",
                "fatigue_remind": Value::Null
            }
        })
        .to_string())
    }

    struct SideButtonSampler {
        path: PathBuf,
        #[cfg(target_os = "macos")]
        tap: *mut std::ffi::c_void,
        last_press: [Option<Instant>; 2],
    }

    impl SideButtonSampler {
        fn relay(&self, event: u8) {
            if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&self.path) {
                let _ = f.write_all(&[event]);
            }
        }

        fn press(&mut self, button: u8) {
            if button != b'4' {
                return;
            }
            let now = Instant::now();
            let slot = &mut self.last_press[(button - b'3') as usize];
            if slot.is_some_and(|prev| now.duration_since(prev) < Duration::from_millis(65)) {
                return;
            }
            *slot = Some(now);
            self.relay(button);
        }
    }

    #[cfg(target_os = "macos")]
    unsafe fn logitech_navigation_gesture(event: *mut std::ffi::c_void) -> u8 {
        unsafe {
            if CGEventGetIntegerValueField(event, 110) != 16
                || CGEventGetIntegerValueField(event, 132) != 4
            {
                return 0;
            }
            let swipe = CGEventGetIntegerValueField(event, 115);
            if swipe != 4 && swipe != 8 {
                return 0;
            }
            let pid = CGEventGetIntegerValueField(event, 41);
            if pid <= 0 {
                return 0;
            }
            let mut buf = [0u8; 4096];
            let len = proc_pidpath(
                pid as i32,
                buf.as_mut_ptr() as *mut std::ffi::c_void,
                buf.len() as u32,
            );
            if len <= 0 {
                return 0;
            }
            let path = PathBuf::from(String::from_utf8_lossy(&buf[..len as usize]).into_owned());
            if path.file_name() != Some(OsStr::new("logioptionsplus_agent")) {
                return 0;
            }
            if swipe == 4 { b'3' } else { b'4' }
        }
    }

    #[cfg(target_os = "macos")]
    fn sample_side_button(path: &Path, owner: u32) -> i32 {
        unsafe extern "C" fn tap_cb(
            _proxy: *mut std::ffi::c_void,
            etype: u32,
            event: *mut std::ffi::c_void,
            context: *mut std::ffi::c_void,
        ) -> *mut std::ffi::c_void {
            unsafe {
                let sampler = &mut *(context as *mut SideButtonSampler);
                if etype == 0xffff_fffe || etype == 0xffff_ffff {
                    CGEventTapEnable(sampler.tap, true);
                } else if etype == 29 {
                    let button = logitech_navigation_gesture(event);
                    if button != 0 {
                        sampler.press(button);
                    }
                } else if etype == 25 {
                    let button = CGEventGetIntegerValueField(event, 3);
                    if button == 3 || button == 4 {
                        sampler.press(b'0' + button as u8);
                    }
                }
                event
            }
        }
        unsafe extern "C" fn hid_cb(
            context: *mut std::ffi::c_void,
            result: i32,
            _sender: *mut std::ffi::c_void,
            value: *mut std::ffi::c_void,
        ) {
            unsafe {
                if result != 0 {
                    return;
                }
                if IOHIDValueGetIntegerValue(value) == 0 {
                    return;
                }
                let sampler = &mut *(context as *mut SideButtonSampler);
                let element = IOHIDValueGetElement(value);
                let page = IOHIDElementGetUsagePage(element);
                let usage = IOHIDElementGetUsage(element);
                if page == 9 && (usage == 4 || usage == 5) {
                    let device = IOHIDElementGetDevice(element);
                    if device.is_null() || IOHIDDeviceConformsTo(device, 1, 2) == 0 {
                        return;
                    }
                    sampler.press(if usage == 4 { b'3' } else { b'4' });
                } else if page == 12 && usage == 548 {
                    sampler.press(b'3');
                } else if page == 12 && usage == 549 {
                    sampler.press(b'4');
                }
            }
        }
        unsafe {
            let mut sampler = SideButtonSampler {
                path: path.to_path_buf(),
                tap: std::ptr::null_mut(),
                last_press: [None, None],
            };
            let ctx = (&mut sampler as *mut SideButtonSampler) as *mut std::ffi::c_void;
            sampler.tap = CGEventTapCreate(1, 0, 1, (1u64 << 25) | (1u64 << 29), tap_cb, ctx);
            let run_loop = CFRunLoopGetCurrent();
            let source = if !sampler.tap.is_null() {
                CFMachPortCreateRunLoopSource(std::ptr::null(), sampler.tap, 0)
            } else {
                std::ptr::null_mut()
            };
            if !source.is_null() {
                CFRunLoopAddSource(run_loop, source, kCFRunLoopDefaultMode);
                CGEventTapEnable(sampler.tap, true);
            }
            let hid = IOHIDManagerCreate(kCFAllocatorDefault, 0);
            let mut hid_status = -1i32;
            if !hid.is_null() {
                let page_key = CFStringCreateWithCString(
                    std::ptr::null(),
                    b"UsagePage\0".as_ptr() as *const std::ffi::c_char,
                    0x0800_0100,
                );
                let usage_key = CFStringCreateWithCString(
                    std::ptr::null(),
                    b"Usage\0".as_ptr() as *const std::ffi::c_char,
                    0x0800_0100,
                );
                let make_match = |page: i32, usage: i32| -> *const std::ffi::c_void {
                    let dict = CFDictionaryCreateMutable(
                        std::ptr::null(),
                        2,
                        &kCFTypeDictionaryKeyCallBacks as *const u8 as *const std::ffi::c_void,
                        &kCFTypeDictionaryValueCallBacks as *const u8 as *const std::ffi::c_void,
                    );
                    let pn = CFNumberCreate(
                        std::ptr::null(),
                        9,
                        (&page as *const i32) as *const std::ffi::c_void,
                    );
                    let un = CFNumberCreate(
                        std::ptr::null(),
                        9,
                        (&usage as *const i32) as *const std::ffi::c_void,
                    );
                    CFDictionarySetValue(dict, page_key, pn);
                    CFDictionarySetValue(dict, usage_key, un);
                    CFRelease(pn);
                    CFRelease(un);
                    dict as *const std::ffi::c_void
                };
                let matches = [
                    make_match(9, 4),
                    make_match(9, 5),
                    make_match(12, 548),
                    make_match(12, 549),
                ];
                let elements = CFArrayCreate(
                    std::ptr::null(),
                    matches.as_ptr(),
                    matches.len() as isize,
                    &kCFTypeArrayCallBacks as *const u8 as *const std::ffi::c_void,
                );
                IOHIDManagerSetDeviceMatching(hid, std::ptr::null());
                IOHIDManagerSetInputValueMatchingMultiple(hid, elements);
                CFRelease(elements);
                for m in matches {
                    CFRelease(m);
                }
                CFRelease(page_key);
                CFRelease(usage_key);
                IOHIDManagerRegisterInputValueCallback(hid, hid_cb, ctx);
                IOHIDManagerScheduleWithRunLoop(hid, run_loop, kCFRunLoopDefaultMode);
                hid_status = IOHIDManagerOpen(hid, 0);
            }
            let mut held = [false; 2];
            while process_alive(owner) {
                CFRunLoopRunInMode(
                    kCFRunLoopDefaultMode,
                    if !source.is_null() { 0.25 } else { 0.008 },
                    0,
                );
                if !source.is_null() {
                    continue;
                }
                for button in 3u32..=4u32 {
                    let down = CGEventSourceButtonState(0, button);
                    let idx = (button - 3) as usize;
                    if down && !held[idx] {
                        sampler.press(b'0' + button as u8);
                    }
                    held[idx] = down;
                }
            }
            if !hid.is_null() {
                IOHIDManagerUnscheduleFromRunLoop(hid, run_loop, kCFRunLoopDefaultMode);
                if hid_status == 0 {
                    IOHIDManagerClose(hid, 0);
                }
                CFRelease(hid);
            }
            if !source.is_null() {
                CFRunLoopRemoveSource(run_loop, source, kCFRunLoopDefaultMode);
                CFRelease(source);
            }
            if !sampler.tap.is_null() {
                CFRelease(sampler.tap);
            }
        }
        0
    }

    #[cfg(windows)]
    fn sample_side_button(path: &Path, owner: u32) -> i32 {
        let mut sampler = SideButtonSampler {
            path: path.to_path_buf(),
            last_press: [None, None],
        };
        let mut held = false;
        while process_alive(owner) {
            let down = unsafe { (GetAsyncKeyState(0x06) as u16 & 0x8000) != 0 };
            if down && !held {
                sampler.press(b'4');
            }
            held = down;
            thread::sleep(Duration::from_millis(8));
        }
        0
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    fn sample_side_button(_path: &Path, owner: u32) -> i32 {
        while process_alive(owner) {
            thread::sleep(Duration::from_millis(250));
        }
        0
    }

    fn finish_launch(target: &Path, staged_target: &Path) -> LResult<()> {
        let started = Instant::now();
        for remaining in (1..=10).rev() {
            let wake = started + Duration::from_secs(11 - remaining);
            let now = Instant::now();
            if wake > now {
                thread::sleep(wake - now);
            }
            if running_game_processes(target, staged_target)?.is_empty() {
                return Err(75);
            }
        }
        Ok(())
    }

    fn format_client_path(path: &Path) -> String {
        #[cfg(target_os = "macos")]
        {
            format!("Z:{}", path.to_string_lossy()).replace('/', "\\")
        }
        #[cfg(not(target_os = "macos"))]
        {
            path.to_string_lossy().into_owned()
        }
    }

    fn run(args: &[String]) -> LResult<()> {
        if args.len() < 2 {
            return Err(10);
        }
        let root = fs::canonicalize(&args[1]).map_err(|_| 10)?;
        if env::var_os("ASTRALIA_LAYOUT").is_none() {
            unsafe {
                env::set_var("ASTRALIA_LAYOUT", root.join("commands/astralia.paths"));
            }
        }
        let paths = load_layout_paths(&root)?;
        let option = if args.len() == 3 { args[2].as_str() } else { "" };
        let first_arg = args.get(2).map(String::as_str).unwrap_or("");
        let explicit_local_login = first_arg == "--local-login";

        if option == "--check-server" {
            return check_server(&root);
        }

        let _lock = if option != "--check" {
            Some(ExclusiveLock::acquire(&root.join("target/staging-start.lock"), 11)?)
        } else {
            None
        };

        if option == "--prune-target" {
            return prune_target(&root, false);
        }
        if option == "--build-server" {
            return build_local_server(&root, &paths, true);
        }

        let config_path = root.join("unique/client-runtime.json");
        let config = if !config_path.try_exists().map_err(|_| 13)? {
            let mut value = json!({});
            #[cfg(target_os = "macos")]
            {
                value["wine"] = Value::String(env::var("ASTRALIA_WINE").map_err(|_| 13)?);
                value["prefix"] = Value::String(env::var("WINEPREFIX").map_err(|_| 13)?);
            }
            value["game"] = Value::String(env::var("ASTRALIA_GAME_DIR").map_err(|_| 13)?);
            value
        } else {
            read_json_file(&config_path, 13)?
        };
        let config_file = |value: &str| configured_path(&config_path, value);

        #[cfg(target_os = "macos")]
        let wine = config_file(config.get("wine").and_then(Value::as_str).ok_or(13)?);
        #[cfg(target_os = "macos")]
        let prefix = config_file(config.get("prefix").and_then(Value::as_str).ok_or(13)?);

        if option == "--warm-wine" {
            #[cfg(target_os = "macos")]
            {
                if !is_executable_file(&wine) || !prefix.is_dir() {
                    return Err(14);
                }
                return start_wine_warmup(&wine, &prefix);
            }
            #[cfg(not(target_os = "macos"))]
            {
                return Ok(());
            }
        }

        let game = match env::var_os("ASTRALIA_GAME_DIR") {
            Some(override_dir) => {
                let p = PathBuf::from(override_dir);
                if p.is_absolute() {
                    p
                } else {
                    env::current_dir().unwrap_or_default().join(p)
                }
            }
            None => config_file(config.get("game").and_then(Value::as_str).ok_or(13)?),
        };
        let deployed = config_file(
            config
                .get("mizuki_executable")
                .and_then(Value::as_str)
                .unwrap_or(""),
        );
        let selected_client = client_executable(&game, &deployed)?;
        let name = selected_client
            .file_stem()
            .and_then(OsStr::to_str)
            .unwrap_or("")
            .to_string();
        let executable_name = format!("{name}.exe");
        let data_name = format!("{name}_Data");

        #[cfg(target_os = "macos")]
        if name.is_empty() || !game.join(&data_name).is_dir() || !is_executable_file(&wine) || !prefix.is_dir() {
            return Err(14);
        }
        #[cfg(not(target_os = "macos"))]
        if name.is_empty() || !game.join(&data_name).is_dir() {
            return Err(14);
        }

        let check_only = option == "--check";
        let official_lock = if !check_only && option != "--server-only" && option != "--mark-bags-read" {
            Some(ExclusiveLock::acquire(&root.join("target/official-start.lock"), 12)?)
        } else {
            None
        };

        let receipt_path = root.join("unique/client-dll-receipt.json");
        if option != "--server-only" && receipt_path.is_file() {
            let receipt = read_json_file(&receipt_path, 21)?;
            if receipt.get("deployment").and_then(Value::as_str) == Some("installed") {
                let plugin = game.join(&data_name).join("Plugins/Astrolabe.dll");
                ensure_local_deployment(
                    &root,
                    &selected_client,
                    &plugin,
                    &receipt,
                    official_lock.is_some(),
                )?;
            }
        }

        let beyond_assets = game.join("BeyondAssets");
        let editor = beyond_assets.join("BeyondAssistEditor/BeyondEditor.exe");
        let has_editor = editor.is_file();

        if check_only {
            let staging = launch_directory(&root, &paths, &selected_client);
            prepare_private_directory(
                &game.join(&data_name).join("SDKCaches"),
                &staging.join(&data_name).join("SDKCaches"),
                true,
            )?;
            return Ok(());
        }

        if name == "YuanShen" {
            unsafe {
                env::set_var("GAME_PACKET_DIAGNOSTICS", "1");
            }
        }
        if let Some(environment) = config.get("server_environment") {
            let obj = environment.as_object().ok_or(15)?;
            for (k, v) in obj {
                let val = v.as_str().ok_or(15)?;
                if !k.starts_with("GAME_SERVER_") && k != "GAME_PACKET_DIAGNOSTICS" {
                    return Err(15);
                }
                unsafe {
                    env::set_var(k, val);
                }
            }
        }

        prepare_live_layout(&root, &paths)?;
        let mizuki = live_root(&root, &paths);
        let menu_state = feature_state(&root, &paths, "menu");
        unsafe {
            env::set_var("MIZUKI_MENU_DIR", &menu_state);
            if env::var_os("GAME_SERVER_METATRON_7252_CALLBACKS").is_none() {
                env::set_var("GAME_SERVER_METATRON_7252_CALLBACKS", "1");
            }
        }

        let preferred_dispatch = match config.get("dispatch") {
            Some(value) => value.as_str().ok_or(13)?.to_owned(),
            None => {
                let server = read_json_file(&server_path(&root), 16)?;
                format!("http://{}", server["sdk_bind"].as_str().ok_or(16)?)
            }
        };

        if option == "--server-only" {
            let _ = ensure_server(&root, &paths, &preferred_dispatch)?;
            return Ok(());
        }

        let launch = launch_directory(&root, &paths, &selected_client);
        clear_stale_game_processes(&game.join(&executable_name), &launch.join(&executable_name))?;

        if option == "--mark-bags-read" {
            #[cfg(target_os = "macos")]
            {
                configure_wine(&wine, &prefix);
                return mark_local_bags_read(&root, Some(&wine), &name);
            }
            #[cfg(not(target_os = "macos"))]
            {
                return mark_local_bags_read(&root, None, &name);
            }
        }

        fs::create_dir_all(&launch).map_err(|_| 55)?;
        for file in [
            executable_name.as_str(),
            "pkg_version",
            "rtlbase.dll",
            "MHYPBase.dll",
        ] {
            let target = if file == "MHYPBase.dll" {
                root.join("unique").join(file)
            } else {
                game.join(file)
            };
            if !target.exists() {
                return Err(51);
            }
            link_entry(&target, &launch.join(file), 51)?;
        }

        let data = launch.join(&data_name);
        if fs::symlink_metadata(&data)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
        {
            if fs::read_link(&data).ok().as_deref() != Some(&game.join(&data_name)) {
                return Err(52);
            }
            let _ = fs::remove_file(&data);
            let _ = fs::remove_dir(&data);
        }
        fs::create_dir_all(data.join("Plugins")).map_err(|_| 55)?;
        prepare_private_directory(
            &game.join(&data_name).join("SDKCaches"),
            &data.join("SDKCaches"),
            false,
        )?;
        if has_editor {
            link_entry(
                &beyond_assets,
                &launch.join(beyond_assets.file_name().unwrap_or_default()),
                52,
            )?;
        }

        for entry in fs::read_dir(game.join(&data_name)).map_err(|_| 52)? {
            let entry = entry.map_err(|_| 52)?;
            let filename = entry.file_name();
            if filename == OsStr::new("Plugins") || private_directory(&filename) {
                continue;
            }
            let link = data.join(&filename);
            let selected = cached_read_path(&entry.path(), &launch);
            if filename.to_str().is_some_and(cacheable_asset) {
                refresh_staged_link(&entry.path(), &selected, &link, &launch)?;
            }
            link_entry(&selected, &link, 52)?;
        }

        for entry in fs::read_dir(game.join(&data_name).join("Plugins")).map_err(|_| 52)? {
            let entry = entry.map_err(|_| 52)?;
            let file = entry.file_name();
            if file != OsStr::new("Astrolabe.dll") && file != OsStr::new("Astrolabe_orig.dll") {
                link_entry(&entry.path(), &data.join("Plugins").join(&file), 52)?;
            }
        }

        if name == "YuanShen" {
            let dest = data.join("Plugins/AstraliaGacha");
            fs::create_dir_all(&dest).map_err(|_| 55)?;
            fs::copy(
                root.join("update/lua/gacha-banner.luac"),
                dest.join("banner.luac"),
            )
            .map_err(|_| 55)?;
        }

        let mut original = game.join(&data_name).join("Plugins/Astrolabe.dll");
        let mut installed_image = PeImage::from_file(&original)?;
        if receipt_path.is_file() {
            let receipt = read_json_file(&receipt_path, 53)?;
            let packaged = root.join("target/host-tools/client-adapter.dll");
            let installed_digest = installed_image.sha256_hex();
            let receipt_target = receipt
                .get("target")
                .and_then(Value::as_str)
                .map(PathBuf::from)
                .unwrap_or_default();
            let orig_sibling = original
                .parent()
                .unwrap_or_else(|| Path::new(""))
                .join("Astrolabe_orig.dll");
            let target_matches = (receipt_target.exists()
                && paths_equivalent(&original, &receipt_target))
                || orig_sibling.is_file();
            let is_installed_match =
                receipt.get("installed_sha256").and_then(Value::as_str)
                    == Some(installed_digest.as_str())
                    || (packaged.is_file()
                        && sha256_file(&packaged).ok().as_deref()
                            == Some(installed_digest.as_str()));
            if target_matches && is_installed_match {
                original = orig_sibling;
                installed_image = PeImage::from_file(&original)?;
                if receipt.get("before_sha256").and_then(Value::as_str)
                    != Some(installed_image.sha256_hex().as_str())
                {
                    return Err(53);
                }
            }
        }

        let original_link = data.join("Plugins/Astrolabe_orig.dll");
        let former_original = game.join(&data_name).join("Plugins/Astrolabe.dll");
        if original != former_original
            && fs::symlink_metadata(&original_link)
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false)
            && fs::read_link(&original_link).ok().as_deref() == Some(&former_original)
        {
            let replacement = PathBuf::from(format!(
                "{}.{}",
                original_link.display(),
                std::process::id()
            ));
            create_link(&original, &replacement, 55)?;
            #[cfg(windows)]
            let _ = fs::remove_file(&original_link);
            if fs::rename(&replacement, &original_link).is_err() {
                let _ = fs::remove_file(&replacement);
                return Err(55);
            }
        }
        link_entry(&original, &original_link, 55)?;

        let adapter = root.join("target/host-tools/client-adapter.dll");
        if !adapter.is_file() {
            return Err(54);
        }
        let actual_exports = installed_image.exports()?;
        let adapter_exports = PeImage::from_file(&adapter)?.exports()?;
        let forwarded = |set: &BTreeSet<String>| -> BTreeSet<String> {
            set.iter()
                .filter(|s| s.starts_with("Astrolabe_"))
                .cloned()
                .collect()
        };
        let actual_fwd = forwarded(&actual_exports);
        if actual_fwd.is_empty() || actual_fwd != forwarded(&adapter_exports) {
            return Err(54);
        }
        fs::copy(&adapter, data.join("Plugins/Astrolabe.dll")).map_err(|_| 55)?;

        let dispatch = ensure_server(&root, &paths, &preferred_dispatch)?;

        let login_config_path = root.join("config/auto-login.json");
        let login_config = if login_config_path.exists() {
            read_json_file(&login_config_path, 17)?
        } else {
            Value::Object(Map::new())
        };
        let local_login = explicit_local_login
            || login_config
                .get("enabled")
                .and_then(Value::as_bool)
                .unwrap_or(true);
        let login_player = login_config
            .get("player")
            .and_then(Value::as_u64)
            .unwrap_or(0) as u32;

        let server_config_path = server_path(&root);
        let server_config = server_settings(&server_config_path)?;
        let login_database = if local_login {
            Some(configured_path(
                &server_config_path,
                server_config
                    .get("database")
                    .and_then(Value::as_str)
                    .ok_or(16)?,
            ))
        } else {
            None
        };

        if let Some(rel) = server_config.get("protocol_profile").and_then(Value::as_str) {
            let profile = configured_path(&server_config_path, rel);
            let dir = if profile.is_dir() {
                profile
            } else {
                profile.parent().unwrap_or_else(|| Path::new("")).to_path_buf()
            };
            let ids = dir.join("resources/boss-presentation-ids.txt");
            if ids.is_file() && fs::metadata(&ids).map(|m| m.len() > 0).unwrap_or(false) {
                let abs_ids = canonical_or_normalized(&ids);
                unsafe {
                    env::set_var("MIZUKI_BOSS_PROFILE_PATH", format_client_path(&abs_ids));
                }
            }
        }

        #[cfg(target_os = "macos")]
        {
            configure_wine(&wine, &prefix);
            if local_login {
                mark_local_bags_read(&root, Some(&wine), &name)?;
            }
            if let Ok(debug) = env::var("ASTRALIA_WINE_DEBUG") {
                unsafe {
                    env::set_var("WINEDEBUG", debug);
                }
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            if local_login {
                mark_local_bags_read(&root, None, &name)?;
            }
        }

        let dispatch_no_scheme = dispatch.trim_start_matches("http://");
        let dispatch_host = dispatch_no_scheme
            .rsplit_once(':')
            .map(|(h, _)| h)
            .unwrap_or("127.0.0.1");
        let local_dns_address = if dispatch_host == "[::1]" {
            "::1"
        } else {
            dispatch_host
        };
        let client_mizuki = format_client_path(&mizuki);
        let button_signal = menu_state.join("side-button.signal");
        if let Some(parent) = button_signal.parent() {
            fs::create_dir_all(parent).map_err(|_| 55)?;
        }
        let _ = File::create(&button_signal);

        unsafe {
            env::set_var("ASTRALIA_LOCAL_DNS_ADDRESS", local_dns_address);
            env::set_var("MIZUKI_MODE", "apply");
            env::set_var("MIZUKI_DISPATCH_URL", &dispatch);
            env::set_var("MIZUKI_ROOT", &client_mizuki);
        }

        let local_session_json = if let Some(ref db) = login_database {
            Some(local_session(db, login_player)?)
        } else {
            None
        };

        let launcher_exe = env::current_exe().map_err(|_| 72)?;
        let extra_start = if explicit_local_login || first_arg == "--compat-mhyp" {
            3
        } else {
            2
        };
        let extra_args: Vec<&str> = args
            .get(extra_start..)
            .unwrap_or(&[])
            .iter()
            .map(String::as_str)
            .collect();

        #[cfg(target_os = "macos")]
        {
            use std::ffi::CString;
            use std::os::unix::ffi::OsStrExt;
            let shim = root.join("target/host-tools/astralia-wine-startup-network.dylib");
            if !shim.is_file() {
                return Err(71);
            }
            unsafe {
                env::set_var("DYLD_INSERT_LIBRARIES", &shim);
            }
            let executable = format_client_path(&launch.join(&executable_name));
            let bootstrap = unsafe { libc::fork() };
            if bootstrap < 0 {
                return Err(72);
            }
            if bootstrap == 0 {
                unsafe {
                    drop(_lock);
                    drop(official_lock);
                    let Ok(c_launch) = CString::new(launch.as_os_str().as_bytes()) else {
                        libc::_exit(126);
                    };
                    if libc::setsid() < 0 || libc::chdir(c_launch.as_ptr()) != 0 {
                        libc::_exit(126);
                    }
                    redirect_detached_io();
                    let owner = libc::getpid().to_string();
                    let sampler = libc::fork();
                    if sampler == 0 {
                        let c_launcher =
                            CString::new(launcher_exe.as_os_str().as_bytes()).unwrap_or_default();
                        let c_flag = CString::new("--sample-side-button").unwrap_or_default();
                        let c_sig =
                            CString::new(button_signal.as_os_str().as_bytes()).unwrap_or_default();
                        let c_owner = CString::new(owner).unwrap_or_default();
                        libc::execl(
                            c_launcher.as_ptr(),
                            c_launcher.as_ptr(),
                            c_flag.as_ptr(),
                            c_sig.as_ptr(),
                            c_owner.as_ptr(),
                            std::ptr::null::<std::ffi::c_char>(),
                        );
                        libc::_exit(127);
                    }
                    let mut sandbox_err: *mut std::ffi::c_char = std::ptr::null_mut();
                    if sandbox_init(
                        LOCAL_NETWORK_POLICY.as_ptr() as *const std::ffi::c_char,
                        0,
                        &mut sandbox_err,
                    ) != 0
                    {
                        if !sandbox_err.is_null() {
                            sandbox_free_error(sandbox_err);
                        }
                        libc::_exit(126);
                    }
                    if let Some(ref session) = local_session_json {
                        let c_key = b"ASTRALIA_LOCAL_LOGIN_JSON\0";
                        let Ok(c_val) = CString::new(session.as_str()) else {
                            libc::_exit(126);
                        };
                        if libc::setenv(
                            c_key.as_ptr() as *const std::ffi::c_char,
                            c_val.as_ptr(),
                            1,
                        ) != 0
                        {
                            libc::_exit(126);
                        }
                    } else if libc::unsetenv(
                        b"ASTRALIA_LOCAL_LOGIN_JSON\0".as_ptr() as *const std::ffi::c_char,
                    ) != 0
                    {
                        libc::_exit(126);
                    }
                    let mut c_args = Vec::new();
                    c_args.push(CString::new(wine.as_os_str().as_bytes()).unwrap_or_default());
                    c_args.push(CString::new("C:\\windows\\system32\\steam.exe").unwrap_or_default());
                    c_args.push(CString::new(executable.as_str()).unwrap_or_default());
                    for a in &extra_args {
                        c_args.push(CString::new(*a).unwrap_or_default());
                    }
                    let mut ptrs: Vec<*const std::ffi::c_char> =
                        c_args.iter().map(|s| s.as_ptr()).collect();
                    ptrs.push(std::ptr::null());
                    libc::execv(ptrs[0], ptrs.as_ptr());
                    libc::_exit(127);
                }
            }

            let deadline = Instant::now() + Duration::from_secs(180);
            loop {
                let games =
                    running_game_processes(&game.join(&executable_name), &launch.join(&executable_name))?;
                if !games.is_empty() {
                    return finish_launch(&game.join(&executable_name), &launch.join(&executable_name));
                }
                let mut status = 0i32;
                let waited = unsafe { libc::waitpid(bootstrap, &mut status, libc::WNOHANG) };
                if waited == bootstrap
                    && (!libc::WIFEXITED(status) || libc::WEXITSTATUS(status) != 0)
                {
                    return Err(73);
                }
                if Instant::now() >= deadline {
                    return Err(74);
                }
                thread::sleep(Duration::from_millis(200));
            }
        }

        #[cfg(not(target_os = "macos"))]
        {
            let mut cmd = Command::new(launch.join(&executable_name));
            cmd.current_dir(&launch)
                .args(&extra_args)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            if let Some(ref session) = local_session_json {
                cmd.env("ASTRALIA_LOCAL_LOGIN_JSON", session);
            } else {
                cmd.env_remove("ASTRALIA_LOCAL_LOGIN_JSON");
            }
            let mut child = cmd.spawn().map_err(|_| 72)?;
            let child_pid = child.id();
            let _ = Command::new(&launcher_exe)
                .arg("--sample-side-button")
                .arg(&button_signal)
                .arg(child_pid.to_string())
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();

            let deadline = Instant::now() + Duration::from_secs(180);
            loop {
                let games =
                    running_game_processes(&game.join(&executable_name), &launch.join(&executable_name))?;
                if !games.is_empty() {
                    return finish_launch(&game.join(&executable_name), &launch.join(&executable_name));
                }
                if let Ok(Some(status)) = child.try_wait() {
                    if !status.success() {
                        return Err(73);
                    }
                }
                if Instant::now() >= deadline {
                    return Err(74);
                }
                thread::sleep(Duration::from_millis(200));
            }
        }
    }

    pub fn entry() -> i32 {
        let args: Vec<String> = env::args().collect();
        if args.len() == 4 && args[1] == "--sample-side-button" {
            let owner = args[3].parse::<u32>().unwrap_or(0);
            return sample_side_button(Path::new(&args[2]), owner);
        }
        match run(&args) {
            Ok(()) => 0,
            Err(code) => code,
        }
    }
}

#[cfg(not(wine_startup_network))]
fn main() {
    std::process::exit(app::entry());
}
