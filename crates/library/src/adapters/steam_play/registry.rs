//! Whether someone is signed in to Steam, from the output of
//! `reg query "HKCU\Software\Valve\Steam\ActiveProcess" /v ActiveUser` (tech design 4.2 step 2).
//! The value is the account's ID (RULE-WINE-29): it is compared with 0 here and dropped; it is
//! never returned, logged or stored.

/// `Some(true)` when the value is a DWORD other than 0, `Some(false)` when it is 0, `None` when
/// the output holds no such value (the key is not there yet, or the query failed).
pub fn parse_active_user(output: &str) -> Option<bool> {
    let _ = output;
    todo!()
}
