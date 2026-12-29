//! What the installer asks of Windows. Only the account of the person: no administrator rights.

use crate::colis::faute;
use crate::place::{OUTIL, PROGRAMME};
use std::io;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use windows::core::{Interface, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, WPARAM};
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::Security::Credentials::{
    CredDeleteW, CredEnumerateW, CredFree, CREDENTIALW, CRED_TYPE_GENERIC,
};
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, IPersistFile, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED, STGM_READ,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, Thread32First, Thread32Next,
    PROCESSENTRY32W, TH32CS_SNAPPROCESS, TH32CS_SNAPTHREAD, THREADENTRY32,
};
use windows::Win32::System::Threading::{
    OpenEventW, OpenProcess, QueryFullProcessImageNameW, SetEvent, TerminateProcess,
    EVENT_MODIFY_STATE, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
};
use windows::Win32::UI::Shell::{
    FileOpenDialog, IFileOpenDialog, IShellItem, IShellLinkW, SHCreateItemFromParsingName,
    ShellLink, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, PostThreadMessageW, MB_ICONERROR, MB_OK, WM_QUIT,
};

fn large(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain([0]).collect()
}
fn mot(w: &[u16]) -> &PCWSTR {
    debug_assert_eq!(w.last(), Some(&0));
    // SAFETY: a PCWSTR is one pointer, and `w` ends with zero; the caller keeps `w` during the call.
    unsafe { &*(&raw const w).cast::<PCWSTR>() }
}

pub fn francais() -> bool {
    // SAFETY: no argument, a number back. The ten low bits are the language: 12 is French.
    unsafe { GetUserDefaultUILanguage() & 0x3ff == 0x0c }
}

pub fn place_libre(d: &Path) -> Option<u64> {
    let la = d.ancestors().find(|a| a.is_dir())?;
    let (w, mut n) = (large(la), 0);
    // SAFETY: Windows writes one number in `n`.
    unsafe { GetDiskFreeSpaceExW(*mot(&w), Some(&mut n), None, None) }.ok()?;
    Some(n)
}

/// Where this account keeps what the installer writes outside the folder. A trial has its own.
#[derive(Clone)]
pub struct Traces {
    /// The folder of a trial. Nothing of the account is read, written or erased then.
    pub essai: Option<PathBuf>,
    pub cle: String,
    pub menu: Option<PathBuf>,
    pub bureau: Option<PathBuf>,
}
const DESINSTALLER: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
const LIEN: &str = "Motion Studio.lnk";
impl Default for Traces {
    fn default() -> Self {
        Self {
            essai: None,
            cle: format!(r"{DESINSTALLER}\MotionStudio"),
            menu: dirs::data_dir().map(|d| d.join(r"Microsoft\Windows\Start Menu\Programs")),
            bureau: dirs::desktop_dir(),
        }
    }
}
/// The same trial folder gives the same key, from one program to the next.
fn empreinte(d: &Path) -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    d.hash(&mut h);
    h.finish()
}
fn de_windows(e: windows::core::Error) -> io::Error {
    faute(e.message())
}
impl Traces {
    /// All apart, in `d`: nothing of the account is written.
    pub fn essai(d: &Path) -> Self {
        Self {
            essai: Some(d.to_path_buf()),
            cle: format!(r"Software\MotionStudio-essai\{:016x}", empreinte(d)),
            menu: Some(d.join("menu")),
            bureau: Some(d.join("bureau")),
        }
    }
    pub fn dossier(&self) -> Option<PathBuf> {
        let c = windows_registry::CURRENT_USER.open(&self.cle).ok()?;
        Some(c.get_string("InstallLocation").ok()?.into())
    }
    /// The program appears in the list of Windows, with the way to remove it.
    pub fn inscris(&self, d: &Path, version: &str, poids: u64) -> io::Result<()> {
        let outil = d.join(OUTIL);
        let c = windows_registry::CURRENT_USER
            .create(&self.cle)
            .map_err(de_windows)?;
        for (nom, mots) in [
            ("DisplayName", "Motion Studio".to_owned()),
            ("DisplayVersion", version.to_owned()),
            ("Publisher", "Motion Design Everything".to_owned()),
            ("InstallLocation", d.display().to_string()),
            ("DisplayIcon", d.join(PROGRAMME).display().to_string()),
            ("UninstallString", format!("\"{}\"", outil.display())),
            (
                "QuietUninstallString",
                format!("\"{}\" --desinstaller --silencieux", outil.display()),
            ),
            (
                "URLInfoAbout",
                "https://github.com/inovachrist-eng/motion-design-everything".to_owned(),
            ),
        ] {
            c.set_string(nom, &mots).map_err(de_windows)?;
        }
        for (nom, n) in [
            ("EstimatedSize", (poids / 1024) as u32),
            ("NoModify", 1),
            ("NoRepair", 1),
        ] {
            c.set_u32(nom, n).map_err(de_windows)?;
        }
        Ok(())
    }
    pub fn relie(&self, d: &Path, bureau: bool) -> io::Result<()> {
        let sur = [(&self.menu, true), (&self.bureau, bureau)];
        for ou in sur.into_iter().filter(|(_, oui)| *oui) {
            if let Some(ou) = ou.0 {
                std::fs::create_dir_all(ou)?;
                lien(&ou.join(LIEN), &d.join(PROGRAMME), d).map_err(de_windows)?;
            }
        }
        Ok(())
    }
    /// Takes away the entry and the shortcuts, only those that lead to this folder.
    pub fn oublie(&self, d: &Path) {
        for p in [&self.menu, &self.bureau].into_iter().flatten() {
            let p = p.join(LIEN);
            if vise(&p).is_some_and(|v| v.starts_with(d)) {
                let _ = std::fs::remove_file(p);
            }
        }
        if self.dossier().is_some_and(|i| meme(&i, d)) {
            let _ = windows_registry::CURRENT_USER.remove_tree(&self.cle);
        }
    }
    pub fn sur_le_bureau(&self) -> bool {
        self.bureau.as_ref().is_some_and(|b| b.join(LIEN).is_file())
    }
}

/// Windows does not tell capitals apart in a path.
fn meme(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}
fn avec_com() {
    // SAFETY: each thread that speaks to the shell says it once; again does nothing.
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
}
fn lien(fichier: &Path, vers: &Path, dans: &Path) -> windows::core::Result<()> {
    avec_com();
    let (f, v, d) = (large(fichier), large(vers), large(dans));
    let m = large("--open");
    // SAFETY: every text ends with zero and outlives its call.
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.SetPath(*mot(&v))?;
        l.SetWorkingDirectory(*mot(&d))?;
        l.SetArguments(*mot(&m))?;
        l.cast::<IPersistFile>()?.Save(*mot(&f), true)
    }
}
fn vise(fichier: &Path) -> Option<PathBuf> {
    avec_com();
    let f = large(fichier);
    let mut b = [0u16; 1024];
    // SAFETY: `b` is filled at most to its length.
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        l.cast::<IPersistFile>()
            .ok()?
            .Load(*mot(&f), STGM_READ)
            .ok()?;
        l.GetPath(&mut b, std::ptr::null_mut(), 0).ok()?;
    }
    Some(lu(&b))
}
fn lu(b: &[u16]) -> PathBuf {
    let n = b.iter().position(|c| *c == 0).unwrap_or(b.len());
    std::ffi::OsString::from_wide(&b[..n]).into()
}

/// The window of Windows to choose a folder. Blocks its thread until the person answers.
pub fn choisis_dossier(parent: isize, depart: &Path) -> Option<PathBuf> {
    avec_com();
    let la = depart.ancestors().find(|a| a.is_dir()).map(large);
    // SAFETY: the texts outlive the calls; the answer is freed after its copy.
    unsafe {
        let d: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        d.SetOptions(FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM).ok()?;
        if let Some(la) = la {
            if let Ok(i) = SHCreateItemFromParsingName::<_, _, IShellItem>(*mot(&la), None) {
                let _ = d.SetFolder(&i);
            }
        }
        d.Show(Some(HWND(parent as *mut _))).ok()?;
        let nom: PWSTR = d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let p = lu(nom.as_wide());
        CoTaskMemFree(Some(nom.0.cast()));
        Some(p)
    }
}
/// Round corners, as Windows gives to the windows it frames itself.
pub fn arrondis(fenetre: isize) {
    let coin = DWMWCP_ROUND;
    // SAFETY: Windows reads one number at this address. Windows 10 does not know it and refuses.
    let _ = unsafe {
        DwmSetWindowAttribute(
            HWND(fenetre as *mut _),
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const coin).cast(),
            size_of_val(&coin) as u32,
        )
    };
}

#[derive(Debug, Clone)]
pub struct EnMarche {
    pub pid: u32,
    pub programme: PathBuf,
}
/// What runs from this folder, this installer aside.
pub fn en_marche(d: &Path) -> Vec<EnMarche> {
    // Windows compares names without their capitals.
    let bas = |p: &Path| p.to_string_lossy().to_lowercase();
    let ici = format!("{}\\", bas(d).trim_end_matches('\\'));
    let mut tous = Vec::new();
    // SAFETY: the snapshot is closed at the end; each entry says its size before it is filled.
    unsafe {
        let Ok(photo) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return tous;
        };
        let mut e = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut suite = Process32FirstW(photo, &mut e);
        while suite.is_ok() {
            let pid = e.th32ProcessID;
            if let Some(p) = chemin(pid).filter(|p| bas(p).starts_with(&ici)) {
                if pid != std::process::id() {
                    tous.push(EnMarche { pid, programme: p });
                }
            }
            suite = Process32NextW(photo, &mut e);
        }
        let _ = CloseHandle(photo);
    }
    tous
}
fn chemin(pid: u32) -> Option<PathBuf> {
    let (mut b, mut n) = ([0u16; 1024], 1024);
    // SAFETY: `n` says the room of `b`, then what was written.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let lu = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n);
        let _ = CloseHandle(h);
        lu.ok()?;
    }
    Some(lu(&b[..n as usize]))
}
pub fn est_le_programme(e: &EnMarche) -> bool {
    e.programme
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case(PROGRAMME))
}
/// Asks the program to leave, as « Quitter » in its icon does: a render in progress goes back in the queue.
/// Then ends the tools an AI had started from this folder.
pub fn ferme(d: &Path) -> io::Result<()> {
    let limite = Instant::now() + Duration::from_secs(25);
    let programmes = || -> Vec<u32> {
        let m = en_marche(d);
        m.iter()
            .filter(|e| est_le_programme(e))
            .map(|e| e.pid)
            .collect()
    };
    let mut restent = programmes();
    demande_de_partir(&restent);
    while !restent.is_empty() {
        if Instant::now() > limite {
            return Err(faute(crate::mots::NE_FERME_PAS.dit()));
        }
        std::thread::sleep(Duration::from_millis(200));
        restent = programmes();
    }
    for e in en_marche(d) {
        // SAFETY: the process was just seen to run from this folder; its handle is closed.
        unsafe {
            if let Ok(h) = OpenProcess(PROCESS_TERMINATE, false, e.pid) {
                let _ = TerminateProcess(h, 0);
                let _ = CloseHandle(h);
            }
        }
    }
    Ok(())
}
fn demande_de_partir(pids: &[u32]) {
    for pid in pids {
        let nom = large(format!("Local\\MotionStudio.Quitte.{pid}"));
        // SAFETY: the name ends with zero and lives during the call; the handle is closed.
        unsafe {
            if let Ok(e) = OpenEventW(EVENT_MODIFY_STATE, false, *mot(&nom)) {
                let _ = SetEvent(e);
                let _ = CloseHandle(e);
            }
        }
    }
    // Versions before 0.5.0 only know this one.
    // SAFETY: as in `en_marche`. A thread without a queue of messages refuses, and nothing happens.
    unsafe {
        let Ok(photo) = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) else {
            return;
        };
        let mut e = THREADENTRY32 {
            dwSize: size_of::<THREADENTRY32>() as u32,
            ..Default::default()
        };
        let mut suite = Thread32First(photo, &mut e);
        while suite.is_ok() {
            if pids.contains(&e.th32OwnerProcessID) {
                let _ = PostThreadMessageW(e.th32ThreadID, WM_QUIT, WPARAM(0), LPARAM(0));
            }
            suite = Thread32Next(photo, &mut e);
        }
        let _ = CloseHandle(photo);
    }
}

/// True when the program that runs is drawing a film.
pub fn rendu_en_cours() -> bool {
    use std::io::{Read, Write};
    let essaie = || -> io::Result<String> {
        let ou = std::net::SocketAddr::from(([127, 0, 0, 1], ms_core::DEFAULT_PORT));
        let mut s = std::net::TcpStream::connect_timeout(&ou, Duration::from_millis(400))?;
        s.set_read_timeout(Some(Duration::from_secs(2)))?;
        write!(
            s,
            "GET /api/queue HTTP/1.1\r\nHost: {ou}\r\nConnection: close\r\n\r\n"
        )?;
        let mut t = String::new();
        s.read_to_string(&mut t)?;
        Ok(t)
    };
    essaie().is_ok_and(|t| t.contains("\"status\":\"running\""))
}

/// The keys of the AIs, that the program had put in the credential store of Windows.
pub fn efface_cles() {
    let (filtre, mut n, mut tous) = (large("MotionStudio/*"), 0, std::ptr::null_mut());
    // SAFETY: Windows gives `n` pointers in one block, given back with `CredFree`.
    unsafe {
        if CredEnumerateW(*mot(&filtre), None, &mut n, &mut tous).is_ok() {
            for c in std::slice::from_raw_parts(tous as *const *const CREDENTIALW, n as usize) {
                let _ = CredDeleteW(PCWSTR((**c).TargetName.0), CRED_TYPE_GENERIC, None);
            }
            CredFree(tous as *const _);
        }
    }
}

pub fn lance(programme: &Path, mots: &[&str]) -> io::Result<()> {
    let mut c = std::process::Command::new(programme);
    if let Some(d) = programme.parent() {
        c.current_dir(d);
    }
    c.args(mots).spawn().map(drop)
}

/// When even the page cannot open.
pub fn previens(mots: &str) {
    let (m, t) = (large(mots), large("Motion Studio"));
    // SAFETY: both texts end with zero and outlive the call.
    unsafe { MessageBoxW(None, *mot(&m), *mot(&t), MB_OK | MB_ICONERROR) };
}
