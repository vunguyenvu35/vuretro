//! Whether someone is signed in to Steam, from the output of
//! `reg query "HKCU\Software\Valve\Steam\ActiveProcess" /v ActiveUser` (tech design 4.2 step 2).
//! The value is the account's ID (RULE-WINE-29): it is compared with 0 here and dropped; it is
//! never returned, logged or stored.

/// `Some(true)` when the value is a DWORD other than 0, `Some(false)` when it is 0, `None` when
/// the output holds no such value (the key is not there yet, or the query failed).
pub fn parse_active_user(output: &str) -> Option<bool> {
    output.lines().find_map(|line| {
        let mut words = line.split_whitespace();
        let (name, kind, value) = (words.next()?, words.next()?, words.next()?);
        if !name.eq_ignore_ascii_case("ActiveUser") || !kind.eq_ignore_ascii_case("REG_DWORD") {
            return None;
        }
        let hex = value
            .strip_prefix("0x")
            .or_else(|| value.strip_prefix("0X"))?;
        u32::from_str_radix(hex, 16).ok().map(|v| v != 0)
    })
}
