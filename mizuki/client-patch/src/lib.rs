
use std::{sync::RwLock};

use lazy_static::lazy_static;
use modules::CcpBlocker;
use windows::Win32::System::Console;
use windows::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
use windows::Win32::Foundation::HINSTANCE;

mod log {

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

static CONSOLE_ENABLED: AtomicBool = AtomicBool::new(false);

pub fn set_console_enabled(enabled: bool) {
    CONSOLE_ENABLED.store(enabled, Ordering::Relaxed);
}

pub fn console_enabled() -> bool {
    CONSOLE_ENABLED.load(Ordering::Relaxed)
}

pub fn path() -> PathBuf {
    std::env::var("MIZUKI_LOG")
        .ok()
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("mizuki-patch.log"))
}

pub fn start_session() {
    let _ = std::fs::write(path(), b"");
}

pub fn write(line: &str) {
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path()) {
        let _ = writeln!(file, "{line}");
    }
}

#[macro_export]
macro_rules! plog {
    ($($arg:tt)*) => {{
        let line = format!($($arg)*);
        if $crate::log::console_enabled() {
            println!("{}", line);
        }
        $crate::log::write(&line);
    }};
}
}
mod proxy {

use std::ffi::CString;

use windows::core::{PCSTR, PCWSTR};
use windows::Win32::Foundation::{HMODULE, HINSTANCE};
use windows::Win32::System::LibraryLoader::{
    GetModuleFileNameW, GetProcAddress, LoadLibraryW,
};

include!(concat!(env!("OUT_DIR"), "/astrolabe_proxy.rs"));

unsafe extern "C" fn missing() -> usize {
    0
}

pub unsafe fn init(module: HINSTANCE) -> bool {
    let stub = missing as unsafe extern "C" fn() -> usize as usize;
    for slot in (&raw mut REAL).as_mut().unwrap() {
        *slot = stub;
    }

    let mut buffer = [0u16; 260];
    let len = GetModuleFileNameW(HMODULE(module.0), &mut buffer) as usize;
    if len == 0 || len >= buffer.len() {
        return false;
    }
    let mut path: Vec<u16> = buffer[..len].to_vec();
    while path.last().is_some_and(|&c| c != b'\\' as u16) {
        path.pop();
    }
    path.extend("Astrolabe_orig.dll\0".encode_utf16());

    let real = match LoadLibraryW(PCWSTR(path.as_ptr())) {
        Ok(handle) => handle,
        Err(_) => return false,
    };

    let mut resolved = 0;
    for (i, name) in NAMES.iter().enumerate() {
        let c_name = CString::new(*name).unwrap();
        if let Some(addr) = GetProcAddress(real, PCSTR(c_name.as_ptr() as *const u8)) {
            REAL[i] = addr as usize;
            resolved += 1;
        } else {
            crate::plog!("[proxy] Astrolabe_orig.dll does not export {name}");
        }
    }

    let _: HMODULE = real;
    resolved == NAMES.len()
}
}
mod interceptor {
use anyhow::{bail, Result};
use ilhook::x64::{
    CallbackOption, HookFlags, HookPoint, HookType, Hooker, JmpBackRoutine, RetnRoutine,
};

pub struct Interceptor {
    pub hooks: Vec<HookPoint>,
}

impl Interceptor {
    pub const fn new() -> Self {
        Self { hooks: Vec::new() }
    }

    pub unsafe fn attach(&mut self, addr: usize, routine: JmpBackRoutine) -> Result<()> {
        let hooker = Hooker::new(
            addr,
            HookType::JmpBack(routine),
            CallbackOption::None,
            0,
            HookFlags::empty(),
        );

        let Ok(hook_point) = hooker.hook() else {
            bail!("Failed to attach 0x{addr:X}")
        };

        self.hooks.push(hook_point);
        Ok(())
    }

    pub unsafe fn replace(&mut self, addr: usize, routine: RetnRoutine) -> Result<()> {
        let hooker = Hooker::new(
            addr,
            HookType::Retn(routine),
            CallbackOption::None,
            0,
            HookFlags::empty(),
        );

        let Ok(hook_point) = hooker.hook() else {
            bail!("Failed to replace 0x{addr:X}")
        };

        self.hooks.push(hook_point);
        Ok(())
    }
}
}
mod marshal {
use std::ffi::CStr;
use crate::util;

use std::sync::OnceLock;

const PTR_TO_STRING_ANSI: &str = "56 48 83 EC 20 48 85 C9 74 ? 48 89 CE E8 ? ? ? ? 48 89 F1 89 C2";
const PTR_TO_STRING_ANSI_OFFSET: usize = 0;
type MarshalPtrToStringAnsi = unsafe extern "system" fn(*const u8) -> *const u8;
static PTR_TO_STRING_ANSI_ADDR: OnceLock<usize> = OnceLock::new();

pub unsafe fn ready() -> bool {
    PTR_TO_STRING_ANSI_ADDR.get().is_some()
}

pub unsafe fn ptr_to_string_ansi(content: &CStr) -> *const u8 {
    if PTR_TO_STRING_ANSI_ADDR.get().is_none() {
        find();
    }
    let Some(address) = PTR_TO_STRING_ANSI_ADDR.get().copied() else {
        return std::ptr::null();
    };

    let func = std::mem::transmute::<usize, MarshalPtrToStringAnsi>(address);
    func(content.to_bytes_with_nul().as_ptr())
}

pub unsafe fn find() {
    if let Some(addr) = util::pattern_scan_il2cpp(module(), PTR_TO_STRING_ANSI) {
        let addr_offset = addr as usize + PTR_TO_STRING_ANSI_OFFSET;
        let _ = PTR_TO_STRING_ANSI_ADDR.set(addr_offset);
        crate::plog!("marshaller_ready");
        return;
    }
    crate::plog!("Failed to find ptr_to_string_ansi");
}

unsafe fn module() -> &'static str {
    util::client_basename().unwrap_or("")
}
}
mod modules {
use std::collections::HashMap;

use anyhow::Result;

use crate::interceptor::Interceptor;

mod ccp_blocker {
use std::ffi::CStr;

use super::{MhyContext, MhyModule, ModuleType};
use anyhow::Result;
use ilhook::x64::Registers;
use windows::{
    core::s,
    Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress},
};

pub struct CcpBlocker;

impl MhyModule for MhyContext<CcpBlocker> {
    unsafe fn init(&mut self) -> Result<()> {
        let winsock2 = GetModuleHandleA(s!("Ws2_32.dll"))?;
        let getaddrinfo = GetProcAddress(winsock2, s!("getaddrinfo"))
            .ok_or_else(|| anyhow::anyhow!("DNS export unavailable"))?;

        self.interceptor
            .attach(getaddrinfo as usize, on_getaddrinfo)
    }

    unsafe fn de_init(&mut self) -> Result<()> {
        Ok(())
    }

    fn get_module_type(&self) -> super::ModuleType {
        ModuleType::CcpBlocker
    }
}

unsafe extern "win64" fn on_getaddrinfo(reg: *mut Registers, _: usize) {
    let host_ptr = (*reg).rcx as *const i8;
    if host_ptr.is_null() {
        return;
    }
    let host = CStr::from_ptr(host_ptr).to_string_lossy();

    if host == "dispatchosglobal.yuanshen.com" || host == "dispatchcnglobal.yuanshen.com" {
        (*reg).rcx = c"0.0.0.0".as_ptr() as u64;
    }
}
}
mod http {
use super::{MhyContext, MhyModule, ModuleType};
use anyhow::Result;
use ilhook::x64::Registers;
use crate::util;

const WEB_REQUEST_UTILS_MAKE_INITIAL_URL: &str = "55 41 56 56 57 53 48 81 EC ?? ?? ?? ?? 48 8D AC 24 ?? ?? ?? ?? 48 C7 45 ?? ?? ?? ?? ?? 48 89 D6 48 89 CF 48 8B 0D ?? ?? ?? ??";
const BROWSER_LOAD_URL: &str = "41 B0 01 E9 08 00 00 00 0F 1F 84 00 00 00 00 00 56 57";
const BROWSER_LOAD_URL_OFFSET: usize = 0x10;

const MAKE_INITIAL_URL_BODY: &str = "48 89 D6 48 89 CF 48 8B 0D ?? ?? ?? ?? E8 ?? ?? ?? ?? 48 85 F6 0F 84";
const PROLOGUE_WINDOW: usize = 0x60;

pub struct Http;

unsafe fn prologue_before(body: usize) -> Option<usize> {
    let from = body.saturating_sub(PROLOGUE_WINDOW);
    let window = std::slice::from_raw_parts(from as *const u8, body - from);
    for offset in (0..window.len()).rev() {
        if window[offset] != 0x55 {
            continue;
        }
        let mut at = offset + 1;
        if at + 1 < window.len() && window[at] == 0x41 && window[at + 1] == 0x56 {
            at += 2;
        }
        if at + 10 > window.len() {
            continue;
        }
        let pushes_match = window[at] == 0x56
            && window[at + 1] == 0x57
            && window[at + 2] == 0x53
            && window[at + 3] == 0x48
            && window[at + 4] == 0x81
            && window[at + 5] == 0xEC;
        if !pushes_match {
            continue;
        }
        let frame = at + 10;
        if frame + 4 <= window.len()
            && window[frame] == 0x48
            && window[frame + 1] == 0x8D
            && window[frame + 2] == 0xAC
            && window[frame + 3] == 0x24
        {
            return Some(from + offset);
        }
    }
    None
}

unsafe fn make_initial_url_site(module: &str) -> Option<usize> {
    if let Some(addr) = util::pattern_scan_il2cpp(module, WEB_REQUEST_UTILS_MAKE_INITIAL_URL) {
        crate::plog!("http_route_site discovery=exact");
        return Some(addr as usize);
    }
    let bodies = util::pattern_scan_il2cpp_all(module, MAKE_INITIAL_URL_BODY);
    if bodies.len() != 1 {
        crate::plog!("http_route_site_body_candidates={}", bodies.len());
        return None;
    }
    let body = bodies[0] as usize;
    let Some(site) = prologue_before(body) else {
        crate::plog!("http_route_site_prologue_missing");
        return None;
    };
    crate::plog!("http_route_site discovery=body body=0x{body:x} site=0x{site:x}");
    Some(site)
}

impl MhyModule for MhyContext<Http> {
    unsafe fn init(&mut self) -> Result<()> {

        let web_request_utils_make_initial_url = make_initial_url_site(self.assembly_name);
        if let Some(addr) = web_request_utils_make_initial_url {
            crate::plog!("http_route_hook_ready");
            self.interceptor.attach(
                addr as usize,
                on_make_initial_url,
            )?;
        }
        else
        {
            anyhow::bail!("managed HTTP route site unavailable");
        }

        let browser_load_url = util::pattern_scan_il2cpp(self.assembly_name, BROWSER_LOAD_URL);
        if let Some(addr) = browser_load_url {
            let addr_offset = addr as usize + BROWSER_LOAD_URL_OFFSET;
            crate::plog!("browser_route_hook_ready");
            self.interceptor.attach(
                addr_offset,
                on_browser_load_url,
            )?;
        }
        else
        {
            crate::plog!("Failed to find browser_load_url");
        }

        Ok(())
    }

    unsafe fn de_init(&mut self) -> Result<()> {
        Ok(())
    }

    fn get_module_type(&self) -> super::ModuleType {
        ModuleType::Http
    }
}

fn is_redirectable(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

unsafe fn rewrite_in_place(string: *mut u8) -> bool {
    if string.is_null() || !crate::util::writable_span(string as usize, 20) {
        return false;
    }
    let length = *(string.add(16) as *const i32);
    if length <= 0 {
        return false;
    }
    let Some(span) = (length as usize).checked_mul(2).and_then(|bytes| bytes.checked_add(20)) else {
        return false;
    };
    if !crate::util::writable_span(string as usize, span) {
        return false;
    }
    let chars = string.add(20) as *mut u16;
    let slice = std::slice::from_raw_parts(chars as *const u8, (length as usize) * 2);
    let Some(url) = crate::util::decode_utf16le(slice) else { return false; };

    let route = url.split('?').next().unwrap_or("<url>");
    crate::plog!("http_route_seen target={route}");

    if !is_redirectable(&url) {
        return false;
    }
    let Some(new_url) = crate::route::rewrite(&url) else { return false; };
    let encoded: Vec<u16> = new_url.encode_utf16().collect();
    if encoded.len() > length as usize {
        crate::plog!("http_route_skipped_length original={} rewritten={}", length, encoded.len());
        return false;
    }
    if !crate::util::writable_span(string as usize, 20 + encoded.len() * 2) {
        crate::plog!("http_route_skipped_unwritable");
        return false;
    }
    std::ptr::copy_nonoverlapping(encoded.as_ptr(), chars, encoded.len());
    *(string.add(16) as *mut i32) = encoded.len() as i32;
    true
}

unsafe extern "win64" fn on_make_initial_url(reg: *mut Registers, _: usize) {
    if rewrite_in_place((*reg).rcx as *mut u8) {
        crate::plog!("http_route_applied");
    }
}

unsafe extern "win64" fn on_browser_load_url(reg: *mut Registers, _: usize) {
    if rewrite_in_place((*reg).rdx as *mut u8) {
        crate::plog!("browser_route_applied");
    }
}
}
mod misc {
use super::{MhyContext, MhyModule, ModuleType};
use anyhow::Result;
use ilhook::x64::Registers;
use crate::util;
pub struct Misc;

const SET_CUSTOM_PROPERTY_FLOAT: &str = "48 89 5C 24 ?? 48 89 74 24 ?? 57 48 83 EC ?? 0F 29 74 24 ?? 0F 28 F2 41 0F B6 F9 8B F2 48 8B D9 48 85 C9 74 ?? E8 ?? ?? ?? ?? 48 85 C0 74 ?? 40 84 FF 0F 28 D6 8B D6 48 8B C8 41 0F 95 C1 48 8B 5C 24 ?? 48 8B 74 24 ?? 0F 28 74 24 ?? 48 83 C4 ?? 5F E9 ?? ?? ?? ?? 48 8B CB E8 ?? ?? ?? ?? CC 48 89 5C 24 ??";

impl MhyModule for MhyContext<Misc> {
    unsafe fn init(&mut self) -> Result<()> {
        let set_custom_property_float = util::pattern_scan_code(self.assembly_name, SET_CUSTOM_PROPERTY_FLOAT);
        if let Some(addr) = set_custom_property_float {
            crate::plog!("misc_hook_ready");
            self.interceptor.replace(
                addr as usize,
                set_custom_property_float_replacement,
            )?;
        }
        else
        {
            crate::plog!("Failed to find set_custom_property_float");
        }

        Ok(())
    }

    unsafe fn de_init(&mut self) -> Result<()> {
        Ok(())
    }

    fn get_module_type(&self) -> super::ModuleType {
        ModuleType::Misc
    }
}

unsafe extern "win64" fn set_custom_property_float_replacement(
    _: *mut Registers,
    _: usize,
    _: usize,
) -> usize {
    0
}
}
mod ping_display {
use super::{MhyContext,MhyModule,ModuleType};
use anyhow::{ensure,Result};
use ilhook::x64::Registers;
use windows::{core::PCWSTR,Win32::System::LibraryLoader::GetModuleHandleW};
pub struct PingDisplay;
extern "C" {fn mizuki_ping_display_sites(base:usize,out:*mut usize,capacity:u32)->u32;}
impl MhyModule for MhyContext<PingDisplay> {
 unsafe fn init(&mut self)->Result<()> {
  let wide=crate::util::wide_str(self.assembly_name);
  let base=GetModuleHandleW(PCWSTR(wide.as_ptr()))?.0 as usize;
  let mut sites=[0usize;2];
  ensure!(mizuki_ping_display_sites(base,sites.as_mut_ptr(),2)==2,"RTT: presentation pair absent or ambiguous");
  for entry in sites {self.interceptor.attach(entry,zero_rtt)?;crate::plog!("ping_display_zero_path rva={:x} discovery=cpp-structural",entry-base);}
  crate::plog!("ping_display_zero_ready discovery=cpp-structural paths=2");Ok(())
 }
 unsafe fn de_init(&mut self)->Result<()>{Ok(())}
 fn get_module_type(&self)->ModuleType{ModuleType::PingDisplay}
}
unsafe extern "win64" fn zero_rtt(reg:*mut Registers,_:usize){(*reg).r8=0;}
}
mod boss_presentation {
use super::{MhyContext,MhyModule,ModuleType};
use anyhow::{ensure,Result};
use ilhook::x64::Registers;
use windows::{core::PCWSTR,Win32::System::LibraryLoader::GetModuleHandleW};
pub struct BossPresentation;
static MODEL_OFFSET: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
extern "C" {
 fn mizuki_boss_presentation_pre_gate_site(offset:*mut u32)->usize;
 fn mizuki_boss_presentation_site(base:usize)->usize;
 fn mizuki_boss_presentation_init_site()->usize;
 fn mizuki_boss_presentation_ready_fallback(owner:usize,model_offset:u32)->bool;
 fn mizuki_boss_presentation_registration(model:usize)->u32;
 fn mizuki_boss_gauge_init_site()->usize;
 fn mizuki_boss_gauge_fallback(gauge:usize)->bool;
 fn mizuki_boss_gauge_update_site()->usize;
 fn mizuki_boss_gauge_route_update(gauge:usize)->u32;
 fn mizuki_boss_record_label()->*const std::os::raw::c_char;
 fn mizuki_boss_gate_model_in_rcx()->bool;
}
impl MhyModule for MhyContext<BossPresentation> {
 unsafe fn init(&mut self)->Result<()> {
  let wide=crate::util::wide_str(self.assembly_name);
  let base=GetModuleHandleW(PCWSTR(wide.as_ptr()))?.0 as usize;
  let site=mizuki_boss_presentation_site(base);
  ensure!(site!=0,"unsupported boss presentation registration site");
  let init=mizuki_boss_presentation_init_site();
  ensure!(init!=0,"unsupported boss presentation initialization site");
  let gauge=mizuki_boss_gauge_init_site();
  ensure!(gauge!=0,"unsupported boss gimmick gauge initialization site");
  let update=mizuki_boss_gauge_update_site();
  ensure!(update!=0,"unsupported boss gimmick gauge update site");
  let label=std::ffi::CStr::from_ptr(mizuki_boss_record_label())
   .to_string_lossy().into_owned();
  self.interceptor.attach(update,update_gauge)?;
  self.interceptor.attach(gauge,initialize_gauge)?;
  self.interceptor.attach(init,initialize)?;
  let mut model_offset=0;
  let pre_gate=mizuki_boss_presentation_pre_gate_site(&mut model_offset);
  if pre_gate!=0 {
   MODEL_OFFSET.store(model_offset,std::sync::atomic::Ordering::Relaxed);
   self.interceptor.attach(pre_gate,ready)?;
  }
  self.interceptor.attach(site,gate)?;
  crate::plog!("boss_presentation_fallback_ready record={label} model_init={:x} pre_gate={:x} source=MonsterExcel scope=missing-placement gimmick-gauge=update-routing-v2",init-base,pre_gate-base.min(pre_gate));Ok(())
 }
 unsafe fn de_init(&mut self)->Result<()>{Ok(())}
 fn get_module_type(&self)->ModuleType{ModuleType::BossPresentation}
}
unsafe extern "win64" fn ready(reg:*mut Registers,_:usize) {
 if (*reg).rax & 0xff != 0 { return; }
 let offset=MODEL_OFFSET.load(std::sync::atomic::Ordering::Relaxed);
 if mizuki_boss_presentation_ready_fallback((*reg).rdi as usize,offset) { (*reg).rax|=1; }
}
unsafe extern "win64" fn update_gauge(reg:*mut Registers,_:usize) {
 let id=mizuki_boss_gauge_route_update((*reg).rsi as usize);
 if id!=0 {
  crate::plog!("boss_gimmick_gauge_routed monster={} stage=update",id);
 }
}
unsafe extern "win64" fn initialize_gauge(reg:*mut Registers,_:usize) {
 if mizuki_boss_gauge_fallback((*reg).rsi as usize) {
  (*reg).rax=1;
 }
}
unsafe extern "win64" fn initialize(reg:*mut Registers,_:usize) {
 let id=mizuki_boss_presentation_registration((*reg).rsi as usize);
 if id!=0 {
  static LAST:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
  if LAST.swap(id,std::sync::atomic::Ordering::Relaxed)!=id {
   crate::plog!("boss_presentation_classified monster={id}");
  }
 }
}
unsafe extern "win64" fn gate(reg:*mut Registers,_:usize) {
 let model=if mizuki_boss_gate_model_in_rcx(){(*reg).rcx}else{(*reg).r8};
 let monster=mizuki_boss_presentation_registration(model as usize);
 if monster!=0 {
  (*reg).rflags|=1<<6;
  static LAST:std::sync::atomic::AtomicU32=std::sync::atomic::AtomicU32::new(0);
  if LAST.swap(monster,std::sync::atomic::Ordering::Relaxed)!=monster {
   crate::plog!("boss_upper_bar_registration monster={monster}");
  }
 }
}
}
pub mod security {
use std::ffi::CString;

use crate::marshal;

use super::{MhyContext, MhyModule, ModuleType};
use anyhow::Result;
use ilhook::x64::Registers;
use crate::util;

const MHYRSA_PERFORM_CRYPTO_ACTION: &str = "E8 ? ? ? ? 48 83 C4 20 66 41 C7 06 30 82";
const KEY_SIGN_CHECK: &str = "E8 ? ? ? ? 48 83 C4 30 84 C0 74 ? 41 8B 04 24";
const KEY_SIGN_CHECK_OFFSET: usize = 0x5;
const CNCB_RSA_RESULT: &str = "48 83 C4 30 48 89 C6 48 85 FF 0F 85 29 FF FF FF";
const CNCB_RSA_DECRYPT_INPUT: &[u8] = b"\x48\x8b\x45\xf8\x4c\x8b\x00\x48\x8b\x45\xf0\x8b\x10\x48\x8b\x45\xe8\x48\x8b\x08\x48\x83\xec\x30\x89\x5c\x24\x20\x49\x89";
const SDK_RSA_ENCRYPT: &str = "41 57 41 56 41 55 41 54 56 57 55 53 48 83 EC ? ? 89 ? 48 89 CE 48 8B 0D ? ? ? ? E8 ? ? ? ? ? 89 ? C6 40 ? 01 48 89 C1 BA 00 04 00 00 45 31 C0 E8 ? ? ? ? 48 85 F6";
unsafe fn sdk_rsa_site(module: &str) -> Option<*mut u8> {
    util::pattern_scan_il2cpp(module, SDK_RSA_ENCRYPT)
}

const KEY_SIZE: usize = 268;
static SERVER_PUBLIC_KEY: &[u8] = include_bytes!("../server_public_key.bin");
static SDK_PUBLIC_KEY: &str = include_str!("../sdk_public_key.xml");

pub struct Security;

pub unsafe fn probe(module: &str) -> bool {
    let action = util::pattern_scan_code(module, MHYRSA_PERFORM_CRYPTO_ACTION).is_some();
    let signature = util::pattern_scan_code(module, KEY_SIGN_CHECK).is_some();
    let sdk = sdk_rsa_site(module).is_some();
    crate::plog!("rsa_sites action={} signature={} sdk={}", action, signature, sdk);
    action && signature && sdk
}

impl MhyModule for MhyContext<Security> {
    unsafe fn init(&mut self) -> Result<()> {
        anyhow::ensure!(SERVER_PUBLIC_KEY.len() == KEY_SIZE, "signing key shape mismatch");
        anyhow::ensure!(
            util::pattern_scan_code(self.assembly_name, MHYRSA_PERFORM_CRYPTO_ACTION).is_some()
            && util::pattern_scan_code(self.assembly_name, KEY_SIGN_CHECK).is_some(),
            "RSA hook sites unavailable"
        );

        let mhyrsa_perform_crypto_action = util::pattern_scan_code(self.assembly_name, MHYRSA_PERFORM_CRYPTO_ACTION);
        if let Some(addr) = mhyrsa_perform_crypto_action {
            crate::plog!("rsa_action_hook_ready");
            self.interceptor.attach(
                addr as usize,
                on_mhy_rsa,
            )?;
        }
        else
        {
            crate::plog!("Failed to find mhyrsa_perform_crypto_action");
        }

        let key_sign_check = util::pattern_scan_code(self.assembly_name, KEY_SIGN_CHECK);
        if let Some(addr) = key_sign_check {
            let addr_offset = addr as usize + KEY_SIGN_CHECK_OFFSET;
            crate::plog!("rsa_signature_hook_ready");
            self.interceptor.attach(
                addr_offset as usize,
                after_key_sign_check,
            )?;
            let cncb_result = self.assembly_name.eq_ignore_ascii_case("YuanShen.exe")
                .then(|| util::pattern_scan_code(self.assembly_name, CNCB_RSA_RESULT))
                .flatten()
                .filter(|&result| result as usize == addr as usize + 0x135);
            if let Some(result) = cncb_result {
                match self.interceptor.attach(result as usize, after_cncb_rsa_operation) {
                    Ok(()) => crate::plog!("cncb_rsa_result_hook_ready"),
                    Err(error) => crate::plog!("cncb_rsa_result_hook_unavailable: {}", error),
                }
                let input = result.sub(0x24);
                if std::slice::from_raw_parts(input, CNCB_RSA_DECRYPT_INPUT.len()) == CNCB_RSA_DECRYPT_INPUT {
                    match self.interceptor.attach(input as usize, before_cncb_rsa_decrypt) {
                        Ok(()) => crate::plog!("cncb_rsa_decrypt_input_hook_ready"),
                        Err(error) => crate::plog!("cncb_rsa_decrypt_input_hook_unavailable: {}", error),
                    }
                }
            }
        }
        else
        {
            crate::plog!("Failed to find key_sign_check");
        }


        let sdk_util_rsa_encrypt = sdk_rsa_site(self.assembly_name);
        if let Some(addr) = sdk_util_rsa_encrypt {
            if marshal::ready() {
                crate::plog!("sdk_rsa_hook_ready");
                self.interceptor.attach(
                    addr as usize,
                    on_sdk_util_rsa_encrypt,
                )?;
            } else {
                crate::plog!("sdk_rsa_hook_unavailable_marshaller; dispatch RSA hooks remain active");
            }
        }
        else
        {
            crate::plog!("sdk_rsa_hook_unavailable; dispatch RSA hooks remain active");
        }
        Ok(())
    }

    unsafe fn de_init(&mut self) -> Result<()> {
        Ok(())
    }

    fn get_module_type(&self) -> super::ModuleType {
        ModuleType::Security
    }
}

unsafe extern "win64" fn after_key_sign_check(reg: *mut Registers, _: usize) {
    crate::plog!("rsa_signature_hook_executed original_ok={}", (*reg).rax as u8 != 0);
    (*reg).rax = 1
}

unsafe extern "win64" fn after_cncb_rsa_operation(reg: *mut Registers, _: usize) {
    let selector = (*reg).r12 as usize;
    if util::writable_span(selector, std::mem::size_of::<u32>()) {
        let operation = std::ptr::read_unaligned(selector as *const u32);
        crate::plog!("cncb_rsa_operation operation={} result_present={}", operation, (*reg).rax != 0);
    }
}

unsafe extern "win64" fn before_cncb_rsa_decrypt(reg: *mut Registers, _: usize) {
    let Some(slot) = ((*reg).rbp as usize).checked_sub(0x10) else { return };
    if !util::writable_span(slot, std::mem::size_of::<usize>()) { return; }
    let length = std::ptr::read_unaligned(slot as *const usize);
    if !util::writable_span(length, std::mem::size_of::<u32>()) { return; }
    let length = std::ptr::read_unaligned(length as *const u32) as usize;
    let Some(input_slot) = slot.checked_sub(8) else { return };
    let fingerprint = if length == 256 && util::writable_span(input_slot, 8) {
        let indirect = std::ptr::read_unaligned(input_slot as *const usize);
        let pointer = if util::writable_span(indirect, 8) {
            std::ptr::read_unaligned(indirect as *const usize)
        } else { 0 };
        if util::writable_span(pointer, length) {
            std::slice::from_raw_parts(pointer as *const u8, length).iter().fold(
                0xcbf29ce484222325u64,
                |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3),
            )
        } else { 0 }
    } else { 0 };
    crate::plog!("cncb_rsa_decrypt_input bytes={} fingerprint={:016x}", length, fingerprint);
}

unsafe extern "win64" fn on_mhy_rsa(reg: *mut Registers, _: usize) {
    if ((*reg).r8 as usize).checked_sub(3) == Some(KEY_SIZE) && (*reg).r13 != 0 {
        if !util::writable_span((*reg).r13 as usize, SERVER_PUBLIC_KEY.len()) {
            crate::plog!("rsa_key_replacement_rejected_buffer");
            return;
        }
        std::ptr::copy_nonoverlapping(
            SERVER_PUBLIC_KEY.as_ptr(),
            (*reg).r13 as *mut u8,
            SERVER_PUBLIC_KEY.len(),
        );
        crate::plog!("rsa_key_replacement_executed");
    }
}

unsafe extern "win64" fn on_sdk_util_rsa_encrypt(reg: *mut Registers, _: usize) {
    (*reg).rcx =
        marshal::ptr_to_string_ansi(CString::new(SDK_PUBLIC_KEY).unwrap().as_c_str()) as u64;
    crate::plog!("sdk_rsa_key_replacement_executed");
}
}
mod winhttp {

use super::{MhyContext, MhyModule, ModuleType};
use anyhow::Result;
use ilhook::x64::Registers;
use windows::{
    core::s,
    Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA},
};

pub struct WinHttp;

impl MhyModule for MhyContext<WinHttp> {
    unsafe fn init(&mut self) -> Result<()> {
        let winhttp = match LoadLibraryA(s!("winhttp.dll")) {
            Ok(handle) if !handle.is_invalid() => handle,
            _ => {
                anyhow::bail!("native SDK route library unavailable");
            }
        };

        for (name, routine) in [
            (
                s!("WinHttpConnect"),
                on_winhttp_connect as unsafe extern "win64" fn(*mut Registers, usize),
            ),
        ] {
            match GetProcAddress(winhttp, name) {
                Some(addr) => {
                    crate::plog!("winhttp_hook_ready");
                    self.interceptor.attach(addr as usize, routine)?;
                }
                None => anyhow::bail!("native SDK route export unavailable"),
            }
        }

        for (name, callback) in [
            (s!("WinHttpOpen"), local_session_open as unsafe extern "win64" fn(*mut Registers, usize, usize) -> usize),
            (s!("WinHttpOpenRequest"), local_open as unsafe extern "win64" fn(*mut Registers, usize, usize) -> usize),
            (s!("WinHttpSendRequest"), local_send),
            (s!("WinHttpCloseHandle"), local_close),
        ] {
            let addr = GetProcAddress(winhttp, name).ok_or_else(|| anyhow::anyhow!("native SDK proxy export unavailable"))?;
            self.interceptor.replace(addr as usize, callback)?;
        }
        crate::plog!("local_sdk_proxy_hooks_ready");

        Ok(())
    }

    unsafe fn de_init(&mut self) -> Result<()> {
        Ok(())
    }

    fn get_module_type(&self) -> ModuleType {
        ModuleType::WinHttp
    }
}

unsafe fn stack_arg(reg: *mut Registers, offset: usize) -> usize {
    *(((*reg).rsp as usize + offset) as *const usize)
}
unsafe extern "win64" fn local_session_open(reg: *mut Registers, original: usize, _: usize) -> usize {
    extern "C" { fn astralia_local_sdk_session_open(original: usize, agent: usize, access: u32, proxy: usize, bypass: usize, flags: u32) -> usize; }
    astralia_local_sdk_session_open(original, (*reg).rcx as usize, (*reg).rdx as u32, (*reg).r8 as usize, (*reg).r9 as usize, stack_arg(reg,0x28) as u32)
}
unsafe extern "win64" fn local_open(reg: *mut Registers, original: usize, _: usize) -> usize {
    extern "C" { fn astralia_local_sdk_open(original: usize, connect: usize, verb: usize, path: usize, version: usize, referrer: usize, accept: usize, flags: u32) -> usize; }
    astralia_local_sdk_open(original, (*reg).rcx as usize, (*reg).rdx as usize, (*reg).r8 as usize, (*reg).r9 as usize, stack_arg(reg,0x28), stack_arg(reg,0x30), stack_arg(reg,0x38) as u32)
}
unsafe extern "win64" fn local_send(reg: *mut Registers, original: usize, _: usize) -> usize {
    extern "C" { fn astralia_local_sdk_send(original: usize, request: usize, headers: usize, headers_len: u32, body: usize, body_len: u32, total: u32, context: usize) -> usize; }
    astralia_local_sdk_send(original, (*reg).rcx as usize, (*reg).rdx as usize, (*reg).r8 as u32, (*reg).r9 as usize, stack_arg(reg,0x28) as u32, stack_arg(reg,0x30) as u32, stack_arg(reg,0x38))
}
unsafe extern "win64" fn local_close(reg: *mut Registers, original: usize, _: usize) -> usize {
    extern "C" { fn astralia_local_sdk_close(original: usize, request: usize) -> usize; }
    astralia_local_sdk_close(original, (*reg).rcx as usize)
}

unsafe fn wide_ptr_to_string(ptr: *const u16) -> String {
    if ptr.is_null() {
        return "<null>".into();
    }
    let mut len = 0usize;
    while len < 2048 && *ptr.add(len) != 0 {
        len += 1;
    }
    String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len))
}

unsafe extern "win64" fn on_winhttp_connect(reg: *mut Registers, _: usize) {
    let host = wide_ptr_to_string((*reg).rdx as *const u16);
    crate::plog!("winhttp_route_applied host={host}");

    (*reg).rdx = crate::route::get().host_wide.as_ptr() as u64;
    (*reg).r8 = crate::route::get().port as u64;
}
}

pub use ccp_blocker::CcpBlocker;
pub use http::Http;
pub use ping_display::PingDisplay;
pub use boss_presentation::BossPresentation;
pub use security::Security;
pub use winhttp::WinHttp;

#[derive(Default)]
pub struct ModuleManager {
    modules: HashMap<ModuleType, Box<dyn MhyModule>>,
}
unsafe impl Sync for ModuleManager {}
unsafe impl Send for ModuleManager {}

impl ModuleManager {
    pub unsafe fn enable(&mut self, module: impl MhyModule + 'static) -> Result<()> {
        let mut boxed_module = Box::new(module);
        boxed_module.init()?;
        self.modules
            .insert(boxed_module.get_module_type(), boxed_module);
        Ok(())
    }

    #[allow(dead_code)]
    pub unsafe fn disable(&mut self, module_type: ModuleType) {
        let module = self.modules.remove(&module_type);
        if let Some(mut module) = module {
            module.as_mut().de_init().unwrap();
        }
    }
}

#[derive(Copy, Clone, Hash, PartialEq, Eq)]
pub enum ModuleType {
    Http,
    Security,
    Misc,
    PingDisplay,
    BossPresentation,
    CcpBlocker,
    WinHttp,
}

pub trait MhyModule {
    unsafe fn init(&mut self) -> Result<()>;
    unsafe fn de_init(&mut self) -> Result<()>;
    fn get_module_type(&self) -> ModuleType;
}

pub struct MhyContext<T> {
    pub assembly_name: &'static str,
    pub interceptor: Interceptor,
    _phantom: std::marker::PhantomData<T>,
}

impl<T> MhyContext<T> {
    pub const fn new(assembly_name: &'static str) -> Self {
        Self {
            assembly_name,
            interceptor: Interceptor::new(),
            _phantom: std::marker::PhantomData,
        }
    }
}
}
mod util {
use core::iter::once;
use std::ffi::{c_void, OsStr};

use patternscan::{scan_first_match};
use std::io::Cursor;
use std::os::windows::ffi::OsStrExt;
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Memory::{PAGE_EXECUTE_READWRITE, PAGE_PROTECTION_FLAGS, VirtualProtect};
use windows::core::{s, PCSTR, PCWSTR};
use winapi::um::winnt::{IMAGE_DOS_HEADER, IMAGE_NT_HEADERS,IMAGE_SECTION_HEADER};
use std::slice;

pub fn client_basename() -> Option<&'static str> {
    let mut path = [0u16; 32768];
    let len = unsafe {
        windows::Win32::System::LibraryLoader::GetModuleFileNameW(None, &mut path) as usize
    };
    if len == 0 || len >= path.len() {
        return None;
    }
    let slice = &path[..len];
    let start = slice.iter().rposition(|&c| c == b'\\' as u16 || c == b'/' as u16).map_or(0, |i| i + 1);
    let name = String::from_utf16_lossy(&slice[start..]);
    if name.eq_ignore_ascii_case("GenshinImpact.exe") {
        Some("GenshinImpact.exe")
    } else if name.eq_ignore_ascii_case("YuanShen.exe") {
        Some("YuanShen.exe")
    } else {
        None
    }
}

pub fn wide_str(value: &str) -> Vec<u16> {
    OsStr::new(value).encode_wide().chain(once(0)).collect()
}

pub fn decode_utf16le(bytes: &[u8]) -> Option<String> {
    if bytes.len() % 2 != 0 { return None; }
    let words: Vec<u16> = bytes.chunks_exact(2)
        .map(|v| u16::from_le_bytes([v[0], v[1]])).collect();
    String::from_utf16(&words).ok()
}

pub unsafe fn writable_span(address: usize, bytes: usize) -> bool {
    use windows::Win32::System::Memory::{VirtualQuery, MEMORY_BASIC_INFORMATION,
        MEM_COMMIT, PAGE_GUARD, PAGE_READWRITE, PAGE_WRITECOPY, PAGE_EXECUTE_WRITECOPY};
    if address == 0 || bytes == 0 { return false; }
    let mut info = MEMORY_BASIC_INFORMATION::default();
    if VirtualQuery(Some(address as *const c_void), &mut info,
                    std::mem::size_of::<MEMORY_BASIC_INFORMATION>()) == 0 { return false; }
    let Some(end) = address.checked_add(bytes) else { return false; };
    let Some(region_end) = (info.BaseAddress as usize).checked_add(info.RegionSize) else { return false; };
    info.State == MEM_COMMIT && (info.Protect.0 & PAGE_GUARD.0) == 0 && end <= region_end &&
        [PAGE_READWRITE, PAGE_WRITECOPY, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY]
            .iter().any(|flag| (info.Protect.0 & 0xff) == flag.0)
}

pub unsafe fn disable_memprotect_guard() {
    if is_wine() { return; }
    let ntdll = wide_str("ntdll.dll");
    let ntdll = GetModuleHandleW(PCWSTR::from_raw(ntdll.as_ptr())).unwrap();
    let proc_addr = GetProcAddress(
        ntdll,
        PCSTR::from_raw(c"NtProtectVirtualMemory".to_bytes_with_nul().as_ptr()),
    )
    .unwrap();

    let routine = if is_wine() {
        GetProcAddress(ntdll, s!("NtPulseEvent")).unwrap()
    } else {
        GetProcAddress(ntdll, s!("NtQuerySection")).unwrap()
    } as *mut u32;

    let mut old_prot = PAGE_PROTECTION_FLAGS(0);
    VirtualProtect(
        proc_addr as *const usize as *mut c_void,
        1,
        PAGE_EXECUTE_READWRITE,
        &mut old_prot,
    )
    .unwrap();

    let routine_val = *(routine as *const usize);

    let lower_bits_mask = !(0xFFu64 << 32);
    let lower_bits = routine_val & lower_bits_mask as usize;

    let offset_val = *((routine as usize + 4) as *const u32);
    let upper_bits = ((offset_val as usize).wrapping_sub(1) as usize) << 32;

    let result = lower_bits | upper_bits;

    *(proc_addr as *mut usize) = result;

    VirtualProtect(
        proc_addr as *const usize as *mut c_void,
        1,
        old_prot,
        &mut old_prot,
    )
    .unwrap();
}

unsafe fn is_wine() -> bool {
    let module = GetModuleHandleA(s!("ntdll.dll")).unwrap();
    GetProcAddress(module, s!("wine_get_version")).is_some()
}

pub unsafe fn pattern_scan_code(module: &str, pattern: &str) -> Option<*mut u8> {
    let w_module_name = wide_str(module);

    let module_handle = match GetModuleHandleW(PCWSTR::from_raw(w_module_name.as_ptr())) {
        Ok(module) => Some(module.0 as usize),
        Err(_) => panic!("Failed to get module handle"),
    };

    let module_handle_addr = module_handle.unwrap();
    let mod_base = module_handle_addr as *const u8;
    let dos_header = unsafe { &*(mod_base as *const IMAGE_DOS_HEADER) };
    let nt_headers = unsafe { &*((mod_base.offset(dos_header.e_lfanew as isize)) as *const IMAGE_NT_HEADERS) };
    let text_section = nt_headers.OptionalHeader.BaseOfCode as usize;
    let size_of_text = nt_headers.OptionalHeader.SizeOfCode as usize;
    let text_section_offset = mod_base.offset(text_section as isize);
    let text_slice: &[u8] = unsafe { slice::from_raw_parts(text_section_offset, size_of_text) };
    let mut cursor = Cursor::new(text_slice);

    let loc = scan_first_match(&mut cursor, pattern.replace("??", "?").as_str()).unwrap();
    match loc {
        None => None,
        Some(loc) => Some((text_section_offset.wrapping_add(loc)) as *mut u8),
    }
}

pub unsafe fn pattern_scan_il2cpp(module: &str, pattern: &str) -> Option<*mut u8> {
    let (il2cpp_base, il2cpp_size) = il2cpp_section(module)?;
    let il2cpp_slice: &[u8] = unsafe { slice::from_raw_parts(il2cpp_base, il2cpp_size) };
    let mut cursor = Cursor::new(il2cpp_slice);

    let loc = scan_first_match(&mut cursor, pattern.replace("??", "?").as_str()).ok()??;
    Some((il2cpp_base.wrapping_add(loc)) as *mut u8)
}

pub unsafe fn pattern_scan_il2cpp_all(module: &str, pattern: &str) -> Vec<*mut u8> {
    pattern_scan_section_all(module, "il2cpp", pattern)
}

pub unsafe fn pattern_scan_section_all(module: &str, section: &str, pattern: &str) -> Vec<*mut u8> {
    let Some((base, size)) = code_section(module, section) else { return Vec::new(); };
    let mut cursor = Cursor::new(slice::from_raw_parts(base, size));
    match patternscan::scan(&mut cursor, pattern.replace("??", "?").as_str()) {
        Ok(locations) => locations
            .into_iter()
            .map(|loc| base.wrapping_add(loc) as *mut u8)
            .collect(),
        Err(_) => Vec::new(),
    }
}

unsafe fn il2cpp_section(module: &str) -> Option<(*const u8, usize)> {
    code_section(module, "il2cpp")
}

unsafe fn code_section(module: &str, section_name: &str) -> Option<(*const u8, usize)> {
    let w_module_name = wide_str(module);
    let module_handle = match GetModuleHandleW(PCWSTR::from_raw(w_module_name.as_ptr())) {
        Ok(module) => module.0 as usize,
        Err(_) => return None,
    };
    let mod_base = module_handle as *const u8;
    let dos_header = unsafe { &*(mod_base as *const IMAGE_DOS_HEADER) };
    let nt_headers = unsafe { &*((mod_base.offset(dos_header.e_lfanew as isize)) as *const IMAGE_NT_HEADERS) };
    let section_headers = unsafe {
        std::slice::from_raw_parts(
            (mod_base.offset(dos_header.e_lfanew as isize) as *const u8).offset(std::mem::size_of::<IMAGE_NT_HEADERS>() as isize) as *const IMAGE_SECTION_HEADER,
            nt_headers.FileHeader.NumberOfSections as usize,
        )
    };
    let section = section_headers.iter().find(|section| {
        let end = section.Name.iter().position(|&byte| byte == 0).unwrap_or(section.Name.len());
        &section.Name[..end] == section_name.as_bytes() && section.Characteristics & 0x2000_0000 != 0
    });
    let Some(section) = section else {
        crate::plog!("Failed to find executable section {section_name}");
        return None;
    };
    Some((mod_base.offset(section.VirtualAddress as isize), section.SizeOfRawData as usize))
}
}
mod route {
use std::{net::SocketAddr, sync::OnceLock};

pub struct Route {
    pub base: String,
    pub host_wide: Vec<u16>,
    pub port: u16,
}

static ROUTE: OnceLock<Route> = OnceLock::new();

pub fn init() -> anyhow::Result<()> {
    let value = std::env::var("MIZUKI_DISPATCH_URL")
        .map_err(|_| anyhow::anyhow!("explicit local dispatch route required"))?;
    ROUTE.set(parse(&value)?).map_err(|_| anyhow::anyhow!("route already initialized"))?;
    Ok(())
}

fn parse(value: &str) -> anyhow::Result<Route> {
    let authority = value.strip_prefix("http://")
        .ok_or_else(|| anyhow::anyhow!("local HTTP route required"))?
        .trim_end_matches('/');
    let socket: SocketAddr = authority.parse()
        .map_err(|_| anyhow::anyhow!("numeric local route required"))?;
    anyhow::ensure!(socket.ip().is_loopback() && socket.port() != 0,
        "owned loopback route required");
    let host_wide = socket.ip().to_string().encode_utf16().chain(Some(0)).collect();
    Ok(Route { base: format!("http://{socket}"), host_wide, port: socket.port() })
}

pub fn get() -> &'static Route { ROUTE.get().expect("route preflight required") }

pub fn rewrite(url: &str) -> Option<String> {
    rewrite_to(url, &get().base)
}

fn rewrite_to(url: &str, base: &str) -> Option<String> {
    let rest = url.strip_prefix("http://").or_else(|| url.strip_prefix("https://"))?;
    let boundary = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let suffix = &rest[boundary..];
    let separator = if suffix.starts_with('/') { "" } else { "/" };
    Some(format!("{base}{separator}{suffix}"))
}

#[cfg(test)]
include!("route_test.rs");
}
mod url_probe {
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};

static PROBE_DONE: AtomicBool = AtomicBool::new(false);

const MARKERS: [&str; 6] = [
    "autopatch",
    "client_game_res",
    "res_versions_streaming",
    "data_versions_streaming",
    "silence_versions_streaming",
    "client_design_data",
];

const MEM_COMMIT: u32 = 0x1000;
const MEM_PRIVATE: u32 = 0x20000;
const PAGE_GUARD: u32 = 0x100;
const READABLE: u32 = 0x02 | 0x04 | 0x08 | 0x20 | 0x40 | 0x80;
const PAGE: usize = 0x1000;
const CHUNK: usize = 1 << 20;
const OVERLAP: usize = 32;

lazy_static::lazy_static! {
    static ref SEEN: std::sync::Mutex<HashSet<String>> = std::sync::Mutex::new(HashSet::new());
}

#[repr(C)]
struct MemoryBasicInformation {
    base_address: *mut core::ffi::c_void,
    allocation_base: *mut core::ffi::c_void,
    allocation_protect: u32,
    region_size: usize,
    state: u32,
    protect: u32,
    typ: u32,
}

extern "system" {
    fn VirtualQuery(address: *const core::ffi::c_void, info: *mut MemoryBasicInformation, length: usize) -> usize;
    fn ReadProcessMemory(
        process: *mut core::ffi::c_void,
        base: *const core::ffi::c_void,
        buffer: *mut core::ffi::c_void,
        size: usize,
        read: *mut usize,
    ) -> i32;
    fn GetCurrentProcess() -> *mut core::ffi::c_void;
}

fn enabled() -> bool {
    match std::env::var("ASTRALIA_URL_PROBE") {
        Ok(value) => value == "1" || value.eq_ignore_ascii_case("true"),
        Err(_) => false,
    }
}

fn printable(data: &[u8], span: usize) -> String {
    let end = span.min(data.len());
    data[..end]
        .iter()
        .map(|&b| if (32..127).contains(&b) { b as char } else { '.' })
        .collect()
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    let first = needle[0];
    let limit = haystack.len() - needle.len() + 1;
    let mut from = 0usize;
    while from < limit {
        let found = haystack[from..limit].iter().position(|&b| b == first)?;
        let at = from + found;
        if &haystack[at..at + needle.len()] == needle {
            return Some(at);
        }
        from = at + 1;
    }
    None
}

unsafe fn report(slice: &[u8], base: usize, at: usize, reported: &mut usize) {
    let mut start = at;
    while start > 0 && slice[start - 1] >= 32 && slice[start - 1] < 127 {
        start -= 1;
    }
    let mut end = at;
    while end < slice.len() && slice[end] >= 32 && slice[end] < 127 {
        end += 1;
    }
    let snippet = printable(&slice[start..], (end - start).min(300));
    let key: String = snippet.chars().take(120).collect();
    let is_new = match SEEN.lock() {
        Ok(mut seen) => seen.insert(key),
        Err(_) => true,
    };
    if is_new {
        crate::plog!("url_probe\t0x{base:016x}+0x{at:x}\t{snippet}");
        *reported += 1;
    }
}

unsafe fn scan_once() -> usize {
    let process = GetCurrentProcess();
    let mut address = 0x10000usize;
    let max = 0x7ffffffeffffusize;
    let mut reported = 0usize;
    let mut buffer = vec![0u8; CHUNK];
    let mut info = std::mem::zeroed::<MemoryBasicInformation>();
    while address < max {
        if VirtualQuery(address as *const _, &mut info, std::mem::size_of::<MemoryBasicInformation>()) == 0 {
            break;
        }
        let base = info.base_address as usize;
        let size = info.region_size;
        if size == 0 {
            break;
        }
        address = base.checked_add(size).unwrap_or(max);
        if info.state != MEM_COMMIT || info.protect & READABLE == 0 || info.protect & PAGE_GUARD != 0 {
            continue;
        }
        if info.typ != MEM_PRIVATE || size > 1usize << 30 {
            continue;
        }
        let mut offset = 0usize;
        while offset < size {
            let want = CHUNK.min(size - offset);
            let mut got = 0usize;
            let read = ReadProcessMemory(
                process,
                (base + offset) as *const _,
                buffer.as_mut_ptr() as *mut _,
                want,
                &mut got,
            );
            if read == 0 || got == 0 {
                offset += PAGE;
                continue;
            }
            let slice = &buffer[..got];
            for marker in MARKERS {
                let needle = marker.as_bytes();
                let mut from = 0usize;
                while let Some(found) = find(&slice[from..], needle) {
                    let at = from + found;
                    report(slice, base + offset, at, &mut reported);
                    from = at + needle.len();
                    if from >= slice.len() {
                        break;
                    }
                }
            }
            offset += if got < want {
                got.max(PAGE)
            } else {
                want.saturating_sub(OVERLAP).max(PAGE)
            };
        }
    }
    reported
}

pub fn start() {
    if !enabled() {
        return;
    }
    if PROBE_DONE.swap(true, Ordering::Relaxed) {
        return;
    }
    crate::plog!("url_probe_enabled");
    std::thread::Builder::new()
        .name("url-probe".into())
        .spawn(|| {
            std::panic::set_hook(Box::new(|_| {
                crate::log::write("url_probe_panic");
            }));
            for round in 0..240 {
                match std::panic::catch_unwind(|| unsafe { scan_once() }) {
                    Ok(reported) => {
                        if reported > 0 {
                            crate::plog!("url_probe_round {round} reported {reported}");
                        }
                    }
                    Err(_) => crate::log::write("url_probe_scan_failed"),
                }
                std::thread::sleep(std::time::Duration::from_secs(5));
            }
            crate::plog!("url_probe_finished");
        })
        .map(|_| ())
        .map_err(|error| anyhow::anyhow!("url probe thread unavailable: {error}"))
        .ok();
}
}

use crate::modules::{Http, MhyContext, ModuleManager, Security, WinHttp, PingDisplay};

unsafe fn thread_func() {
    std::panic::set_hook(Box::new(|_| {
        crate::log::write("patch_init_failed_rust_panic");
    }));
    extern "C" { fn astralia_autologin_start(); }
    extern "C" { fn astralia_local_sdk_init(); }
    astralia_local_sdk_init();
    astralia_autologin_start();
    let mut module_manager = MODULE_MANAGER.write().unwrap();

    let probe = std::env::var("MIZUKI_MODE").as_deref() == Ok("probe");
    if probe {
        let _ = Console::AllocConsole();
        crate::log::set_console_enabled(true);
    }

    let Some(exe_name) = util::client_basename() else {
        crate::plog!("patch_init_failed_executable_identity");
        return;
    };
    crate::plog!("client_identity_ready");

    if std::env::var("MIZUKI_MODE").as_deref() == Ok("probe") {
        for _ in 0..60 {
            marshal::find();
            if modules::security::probe(&exe_name) && marshal::ready() {
                crate::plog!("rsa_runtime_sites_ready");
                return;
            }
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
        crate::plog!("rsa_runtime_sites_incomplete");
        return;
    }

    if route::init().is_err() {
        crate::plog!("patch_init_failed_local_route");
        return;
    }
    if module_manager.enable(MhyContext::<CcpBlocker>::new("")).is_err() {
        crate::plog!("patch_init_failed_dns_hook");
        return;
    }
    util::disable_memprotect_guard();

    crate::plog!("Initializing modules...");

    url_probe::start();

    marshal::find();
    if !marshal::ready() {
        crate::plog!("rsa_init_failed_marshaller");
    }
    if module_manager.enable(MhyContext::<Http>::new(&exe_name)).is_err() {
        crate::plog!("http_init_failed");
    }

    if module_manager.enable(MhyContext::<WinHttp>::new(&exe_name)).is_err() {
        crate::plog!("winhttp_init_failed");
    }

    crate::plog!("local_route_hooks_initialized");
    install_local_shop(&exe_name);
    modules::security::probe(&exe_name);
    if let Err(error) = module_manager.enable(MhyContext::<Security>::new(&exe_name)) {
        crate::plog!("rsa_init_failed_hooks: {error}");
    }

    if let Err(error) = module_manager.enable(MhyContext::<PingDisplay>::new(&exe_name)) {
        crate::plog!("ping_display_zero_unavailable: {error}");
    }
    crate::plog!("patch_hooks_initialized");
    if let Err(error) = module_manager.enable(MhyContext::<modules::BossPresentation>::new(&exe_name)) {
        crate::plog!("boss_presentation_fallback_unavailable: {error}");
    }
    extern "C" {
        fn mizuki_start();
        fn mizuki_screen_resolution_start();
        fn mizuki_ability_check_bypass_start(register: unsafe extern "C" fn(usize) -> bool);
    }
    mizuki_screen_resolution_start();
    mizuki_ability_check_bypass_start(mizuki_ability_check_register);
    mizuki_start();
}

#[no_mangle]
unsafe extern "C" fn mizuki_ability_check_register(address: usize) -> bool {
    unsafe extern "win64" fn invoke(regs: *mut ilhook::x64::Registers, original: usize, _: usize) -> usize {
        extern "C" {
            fn mizuki_ability_check_invoke(switch_id: u32, method_info: usize, original: usize) -> u8;
        }
        mizuki_ability_check_invoke((*regs).rcx as u32, (*regs).rdx as usize, original) as usize
    }
    let mut hooks = Box::new(interceptor::Interceptor::new());
    if hooks.replace(address, invoke).is_err() { return false; }
    Box::leak(hooks);
    true
}

#[no_mangle]
unsafe extern "C" fn astralia_autologin_register(address: usize) -> bool {
    unsafe extern "win64" fn invoke(regs: *mut ilhook::x64::Registers, original: usize, _: usize) -> usize {
        extern "C" { fn astralia_autologin_invoke(method: usize, params: usize, callback: usize, id: u32, original: usize) -> usize; }
        astralia_autologin_invoke((*regs).rcx as usize, (*regs).rdx as usize, (*regs).r8 as usize, (*regs).r9 as u32, original)
    }
    let mut hooks = Box::new(interceptor::Interceptor::new());
    if hooks.replace(address, invoke).is_err() { return false; }
    Box::leak(hooks);
    true
}

static SHOP_MANAGED_CALLS: std::sync::OnceLock<(usize, usize)> = std::sync::OnceLock::new();
static SHOP_CACHE_RECEIVER: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
#[derive(Clone, Copy)]
enum ShopCatalog {
    Empty,
    Loading,
    Ready(usize),
    Failed(usize, std::time::Instant),
}
thread_local! {
    static LOCAL_SHOP_MANAGER: std::cell::Cell<ShopCatalog> =
        const { std::cell::Cell::new(ShopCatalog::Empty) };
}

static SHOP_PAYMENT_SUCCESS: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

unsafe fn install_local_shop(module: &str) {
    let payment_pattern = "41 57 41 56 56 57 55 53 48 83 EC ?? 4C 89 CE 4C 89 C7 48 89 D3 89 CD 80 3D ?? ?? ?? ?? 00 0F 84 ?? ?? ?? ?? 48 8B 0D ?? ?? ?? ?? E8 ?? ?? ?? ?? 49 89 C6 48 89 C1 E8 ?? ?? ?? ?? 4D 85 F6 0F 84";
    let payment = util::pattern_scan_section_all(module, "il2cpp", payment_pattern);
    if let [success] = payment.as_slice() {
        let _ = SHOP_PAYMENT_SUCCESS.set(*success as usize);
    } else {
        crate::plog!("local_shop_payment_dispatch_unresolved candidates={}", payment.len());
    }
    extern "C" { fn mizuki_local_shop_sites(sites: *mut usize, count: usize) -> bool; }
    let mut sites = [0usize; 6];
    if !mizuki_local_shop_sites(sites.as_mut_ptr(), sites.len()) {
        crate::plog!("local_shop_binding_guard_failed");
        return;
    }
    let [invoke, make_string, receive, request, price, currency] = sites;
    let actions = util::pattern_scan_section_all(module, "il2cpp",
        "48 83 EC 28 49 89 D0 48 89 C8 4C 8B 49 18 48 8B 49 40 48 8D 15 ?? ?? ?? ?? 49 39 D1 74 ?? 48 8B 40 28 48 8D 15 ?? ?? ?? ?? 49 39 D1 75 ?? 4C 8B 49 10 4C 89 C1 48 89 C2 48 83 C4 28 49 FF E1");
    let action = if let [site] = actions.as_slice() { *site as usize } else {
        crate::plog!("local_shop_delegate_unresolved candidates={}", actions.len());
        0
    };
    if SHOP_MANAGED_CALLS.set((make_string, action)).is_err()
        || SHOP_CACHE_RECEIVER.set(receive).is_err() { return; }
    let mut hook = Box::new(interceptor::Interceptor::new());
    if hook.replace(invoke, on_local_shop_invoke).is_err() {
        crate::plog!("local_shop_callback_hook_failed");
        return;
    }
    if hook.replace(request, on_local_shop_request).is_err()
        || [price, currency].into_iter().any(|site| hook.replace(site, on_local_shop_price).is_err()) {
        crate::plog!("local_shop_manager_hook_failed");
        return;
    }
    Box::leak(hook);
    crate::plog!("local_shop_callback_ready");
}

unsafe fn populate_local_shop(manager: usize, refresh: bool) {
    extern "C" { fn mizuki_local_shop_update_manager(manager: usize, make_string: usize, receive: usize) -> bool; }
    let (Some(&(make_string, _)), Some(&receive)) = (SHOP_MANAGED_CALLS.get(), SHOP_CACHE_RECEIVER.get()) else { return; };
    LOCAL_SHOP_MANAGER.with(|seen| {
        if manager == 0 { return; }
        match seen.get() {
            ShopCatalog::Loading => return,
            ShopCatalog::Ready(previous) if previous == manager && !refresh => return,
            ShopCatalog::Failed(previous, retry) if previous == manager && !refresh
                && std::time::Instant::now() < retry => return,
            _ => {}
        }
        seen.set(ShopCatalog::Loading);
        let success = mizuki_local_shop_update_manager(manager, make_string, receive);
        seen.set(if success {
            ShopCatalog::Ready(manager)
        } else {
            ShopCatalog::Failed(manager, std::time::Instant::now() + std::time::Duration::from_secs(2))
        });
        crate::plog!("local_shop_cache_populated success={success}");
    });
}

unsafe extern "win64" fn on_local_shop_request(regs: *mut ilhook::x64::Registers, _: usize, _: usize) -> usize {
    populate_local_shop((*regs).rcx as usize, true);
    0
}

unsafe extern "win64" fn on_local_shop_price(regs: *mut ilhook::x64::Registers, original: usize, _: usize) -> usize {
    let regs = &*regs;
    populate_local_shop(regs.rcx as usize, false);
    let price: unsafe extern "win64" fn(u64, u64, u64) -> usize = std::mem::transmute(original);
    price(regs.rcx, regs.rdx, regs.r8)
}

unsafe extern "win64" fn on_local_shop_invoke(regs: *mut ilhook::x64::Registers, original: usize, _: usize) -> usize {
    extern "C" { fn mizuki_local_shop_reply(callback: usize, make_string: usize, invoke_action: usize) -> bool; }
    extern "C" { fn mizuki_local_shop_complete_payment(callback: usize, success: usize) -> bool; }
    let regs = &*regs;
    let name = regs.rdx as usize;
    if shop_sdk_method_is(name, "login_pay") {
        let queued = SHOP_PAYMENT_SUCCESS.get()
            .is_some_and(|&success| mizuki_local_shop_complete_payment(regs.r9 as usize, success));
        crate::plog!("local_shop_payment_callback_queued success={queued}");
        return 0;
    }
    if shop_sdk_method_is(name, "login_get_product_list") {
        if let Some(&(make_string, invoke_action)) = SHOP_MANAGED_CALLS.get() {
            let success = mizuki_local_shop_reply(regs.r9 as usize, make_string, invoke_action);
            crate::plog!("local_shop_callback_delivered success={success}");
        }
        return 0;
    }
    let invoke: unsafe extern "win64" fn(u64, u64, u64, u64) = std::mem::transmute(original);
    invoke(regs.rcx, regs.rdx, regs.r8, regs.r9);
    0
}

unsafe fn shop_sdk_method_is(name: usize, method: &str) -> bool {
    util::writable_span(name, 20 + method.len() * 2)
        && std::ptr::read_unaligned((name + 16) as *const i32) == method.len() as i32
        && std::slice::from_raw_parts((name + 20) as *const u16, method.len())
            .iter().copied().eq(method.encode_utf16())
}

lazy_static! {
    static ref MODULE_MANAGER: RwLock<ModuleManager> = RwLock::new(ModuleManager::default());
}

#[no_mangle]
#[allow(non_snake_case)]
unsafe extern "system" fn DllMain(module: HINSTANCE, call_reason: u32, _: *mut ()) -> i32 {
    if call_reason == DLL_PROCESS_ATTACH {
        log::start_session();

        if !proxy::init(module) {
            return 0;
        }
        crate::plog!("astrolabe_forwarding_ready");

        if std::thread::Builder::new().spawn(|| thread_func()).is_err() {
            return 0;
        }
    }

    1
}
