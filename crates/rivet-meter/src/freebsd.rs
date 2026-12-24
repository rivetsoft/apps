//! FreeBSD's readings that rivet_xdg::system doesn't give: the battery, from ACPI's sysctls.

use crate::Battery;
use std::ffi::CString;

/// A sysctl that holds an int.
fn int(name: &str) -> Option<i32> {
    let c = CString::new(name).ok()?;
    let mut v: libc::c_int = 0;
    let mut len = std::mem::size_of::<libc::c_int>();
    // SAFETY: v holds len bytes.
    (unsafe { libc::sysctlbyname(c.as_ptr(), (&mut v as *mut libc::c_int).cast(), &mut len, std::ptr::null(), 0) } == 0 && len == std::mem::size_of::<libc::c_int>()).then_some(v)
}

/// The batteries together, as ACPI sums them (`hw.acpi.battery`).
pub(crate) fn battery() -> Option<Battery> {
    if int("hw.acpi.battery.units")? < 1 {
        return None;
    }
    let life = int("hw.acpi.battery.life")?;
    // ACPI's battery state: bit 0 discharging, bit 1 charging.
    let state = int("hw.acpi.battery.state").unwrap_or(0);
    let ac = int("hw.acpi.acline") == Some(1);
    of(life, state, ac)
}

fn of(life: i32, state: i32, ac: bool) -> Option<Battery> {
    (0..=100).contains(&life).then_some(Battery { percent: life as u32, charging: state & 2 != 0 || (ac && state & 1 == 0), watts: None })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_acpi_states() {
        assert_eq!(of(80, 1, false).map(|b| (b.percent, b.charging)), Some((80, false)));
        assert_eq!(of(60, 2, true).map(|b| (b.percent, b.charging)), Some((60, true)));
        assert_eq!(of(100, 0, true).map(|b| (b.percent, b.charging)), Some((100, true)), "full on the charger");
        assert_eq!(of(-1, 7, false), None);
        eprintln!("this computer: {:?}", battery());
    }
}
