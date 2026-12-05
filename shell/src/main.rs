use cheip_shell::controller;
use cheip_shell::store::Store;
use cheip_shell::AppWindow;
use slint::ComponentHandle;

fn main() -> Result<(), slint::PlatformError> {
    // Sul telefono il backend arriva da SLINT_BACKEND (linuxkms-femtovg o linuxkms-software),
    // impostato dal servizio di avvio in base alla presenza della GPU.
    // The shell's code never goes out of RAM: with Android running the phone
    // swaps hard, and a swapped-out shell answered touches after seconds
    // (02/12: 108 MB resident down to 16 MB). All locked while it starts,
    // then only the code (below)
    #[cfg(all(feature = "native", target_os = "linux"))]
    unsafe {
        // MCL_ONFAULT = 4: lock pages as they are used, no prefault
        if libc::mlockall(libc::MCL_CURRENT | libc::MCL_FUTURE | 4) != 0 {
            eprintln!("cheip-shell: mlockall failed, the shell may be swapped out");
        }
    }
    let ui = AppWindow::new()?;
    // Which renderer really runs: SLINT_BACKEND asks, the GPU adapter answers
    // in CHEIP_RENDERER (it falls back to the CPU when the GPU path fails)
    let backend = std::env::var("SLINT_BACKEND").unwrap_or_default();
    let on_cpu = backend.contains("software") || std::env::var("CHEIP_RENDERER").map(|r| r == "software").unwrap_or(false);
    eprintln!("cheip-shell: backend {backend}, renderer {}", if on_cpu { "CPU" } else { "GPU" });
    if on_cpu {
        // Software rendering: instant transitions, flat shadows
        ui.global::<cheip_shell::Theme>().set_lite(true);
    } else if backend.contains("femtovg") || backend.contains("skia") {
        // GPU: animations stay, blurred shadows go (see Theme.flat)
        ui.global::<cheip_shell::Theme>().set_flat(true);
    }
    // After the start only the code stays locked: the shell's own binary and
    // the libraries it draws with. The heap (images, closed screens, caches,
    // about 100 MB) may go to the compressed swap when cold, the pages in use
    // every frame stay in RAM anyway. LLVM comes with Mesa but the Adreno
    // driver does not use it to draw: unlocked too (05/12: 191 MB locked)
    #[cfg(all(feature = "native", target_os = "linux"))]
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(30));
        let Ok(maps) = std::fs::read_to_string("/proc/self/maps") else { return };
        unsafe {
            libc::munlockall();
        }
        for l in maps.lines() {
            let mut f = l.split_whitespace();
            let (Some(range), Some(perm)) = (f.next(), f.next()) else { continue };
            let path = f.nth(3).unwrap_or("");
            // code only (r-x), from files, never LLVM
            if !perm.starts_with("r-x") || !path.starts_with('/') || path.contains("libLLVM") {
                continue;
            }
            let Some((a, b)) = range.split_once('-') else { continue };
            if let (Ok(a), Ok(b)) = (usize::from_str_radix(a, 16), usize::from_str_radix(b, 16)) {
                unsafe {
                    libc::mlock2(a as *const libc::c_void, b - a, libc::MLOCK_ONFAULT);
                }
            }
        }
    });
    let store = Store::open(Store::data_dir());
    let _state = controller::wire(&ui, store, chrono::Local::now().naive_local(), true);
    let _timers = controller::start_timers(&ui, &_state);
    // Tasti volume e accensione dal kernel
    cheip_shell::keys::listen(|k| {
        let _ = slint::invoke_from_event_loop(move || controller::on_key(k));
    });
    ui.run()
}
