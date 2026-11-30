//! Per-phase wall-clock profiler for native builds. Enabled with `BSIM_PROF=1`; the CLI prints the
//! table with `prof::report()`. A no-op on wasm (no clock) and when disabled.

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use std::cell::RefCell;
    use std::sync::OnceLock;
    use std::time::Instant;

    fn on() -> bool {
        static ON: OnceLock<bool> = OnceLock::new();
        *ON.get_or_init(|| std::env::var("BSIM_PROF").is_ok())
    }

    thread_local! {
        static ACC: RefCell<Vec<(&'static str, f64, u64)>> = RefCell::new(Vec::new());
    }

    #[inline]
    pub fn time<R>(name: &'static str, f: impl FnOnce() -> R) -> R {
        if !on() {
            return f();
        }
        let t0 = Instant::now();
        let r = f();
        let dt = t0.elapsed().as_secs_f64();
        ACC.with(|a| {
            let mut a = a.borrow_mut();
            if let Some(e) = a.iter_mut().find(|e| e.0 == name) {
                e.1 += dt;
                e.2 += 1;
            } else {
                a.push((name, dt, 1));
            }
        });
        r
    }

    /// Print accumulated phase times (this thread), largest first.
    pub fn report() {
        if !on() {
            return;
        }
        ACC.with(|a| {
            let mut a = a.borrow().clone();
            let tot: f64 = a.iter().map(|e| e.1).sum();
            a.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap());
            eprintln!("phase profile ({:.2} s in phases):", tot);
            for (n, t, c) in a {
                eprintln!("  {:<18} {:>8.3} s {:>5.1}%  {:>8.1} us/call", n, t, 100.0 * t / tot.max(1e-9), 1e6 * t / c.max(1) as f64);
            }
        });
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    #[inline]
    pub fn time<R>(_name: &'static str, f: impl FnOnce() -> R) -> R {
        f()
    }
    pub fn report() {}
}

pub use imp::{report, time};
