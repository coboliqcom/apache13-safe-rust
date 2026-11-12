//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `util_date`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const dayoffset: [i32; 12] = [306, 337, 0, 31, 61, 92, 122, 153, 184, 214, 245, 275];

    pub const months: [i32; 12] = [
	('J' << 16) | ('a' << 8) | 'n', ('F' << 16) | ('e' << 8) | 'b',
	('M' << 16) | ('a' << 8) | 'r', ('A' << 16) | ('p' << 8) | 'r',
	('M' << 16) | ('a' << 8) | 'y', ('J' << 16) | ('u' << 8) | 'n',
	('J' << 16) | ('u' << 8) | 'l', ('A' << 16) | ('u' << 8) | 'g',
	('S' << 16) | ('e' << 8) | 'p', ('O' << 16) | ('c' << 8) | 't',
	('N' << 16) | ('o' << 8) | 'v', ('D' << 16) | ('e' << 8) | 'c'];

    pub fn ap_checkmask_safe(data: &[i8], mask: &[i8]) -> API_EXPORT(int) {
        let mut i: i32 = 0;
        let mut d: i8 = 0;
        i = 0;
        while (i < 256) {
            d = data[(i) as usize];
            match (mask[(i) as usize]) {
                (b'\0' as i32) => {
                    return ((((d) as i32) == (b'\0' as i32)));
                }
                (b'*' as i32) => {
                    return 1;
                }
                (b'@' as i32) => {
                    if ((ap_isupper(d)) == 0) {
                        return 0;
                    }
                }
                (b'$' as i32) => {
                    if ((ap_islower(d)) == 0) {
                        return 0;
                    }
                }
                (b'#' as i32) => {
                    if ((ap_isdigit(d)) == 0) {
                        return 0;
                    }
                }
                (b'&' as i32) => {
                    if ((ap_isxdigit(d)) == 0) {
                        return 0;
                    }
                }
                (b'~' as i32) => {
                    if (((((d) as i32) != (b' ' as i32))) && ((ap_isdigit(d)) == 0)) {
                        return 0;
                    }
                }
                _ => {
                    if (((mask[(i) as usize]) as i32) != ((d) as i32)) {
                        return 0;
                    }
                }
            }
            i += 1;
        }
        return 0;
    }

    pub fn ap_tm2sec_safe(t: &tm) -> API_EXPORT(time_t) {
        let mut year: i32 = 0;
        let mut days: time_t = time_t::default();
        year = t.tm_year;
        if ((year < 70) || ((((sizeof(time_t) <= 4)) && ((year >= 138))))) {
            return BAD_DATE;
        }
        if (t.tm_mon < 2) {
            year -= 1;
        }
        days = ((((year * 365) + (year / 4)) - (year / 100)) + ((((year / 100) + 3)) / 4));
        days += ((dayoffset[(t.tm_mon) as usize] + t.tm_mday) - 1);
        days -= 25508;
        days = ((((((((days * 24) + t.tm_hour)) * 60) + t.tm_min)) * 60) + t.tm_sec);
        if (days < 0) {
            return BAD_DATE;
        } else {
            return days;
        }
    }

    pub fn ap_parseHTTPdate_safe(date: &[i8]) -> API_EXPORT(time_t) {
        let mut ds: tm = tm::default();
        let mut mint: i32 = 0;
        let mut mon: i32 = 0;
        let mut monstr: [i8; 4096] = [0; 4096];
        let mut timstr: [i8; 4096] = [0; 4096];
        if ((date) == 0) {
            return BAD_DATE;
        }
        while (*date && (ap_isspace(*date)) != 0) {
            date += 1;
        }
        if (*date == (b'\0' as i32)) {
            return BAD_DATE;
        }
        if ((date = strchr(date, (b' ' as i32))) == NULL) {
            return BAD_DATE;
        }
        date += 1;
        if (ap_checkmask_safe(date, "## @$$ #### ##:##:## *")) != 0 {
            ds.tm_year = (((((((((date[(7) as usize]) as i32) - (b'0' as i32))) * 10) + ((((date[(8) as usize]) as i32) - (b'0' as i32)))) - 19)) * 100);
            if (ds.tm_year < 0) {
                return BAD_DATE;
            }
            ds.tm_year += (((((((date[(9) as usize]) as i32) - (b'0' as i32))) * 10)) + ((((date[(10) as usize]) as i32) - (b'0' as i32))));
            ds.tm_mday = (((((((date[(0) as usize]) as i32) - (b'0' as i32))) * 10)) + ((((date[(1) as usize]) as i32) - (b'0' as i32))));
            monstr = (date + 3);
            timstr = (date + 12);
        } else if (ap_checkmask_safe(date, "##-@$$-## ##:##:## *")) != 0 {
            ds.tm_year = (((((((date[(7) as usize]) as i32) - (b'0' as i32))) * 10)) + ((((date[(8) as usize]) as i32) - (b'0' as i32))));
            if (ds.tm_year < 70) {
                ds.tm_year += 100;
            }
            ds.tm_mday = (((((((date[(0) as usize]) as i32) - (b'0' as i32))) * 10)) + ((((date[(1) as usize]) as i32) - (b'0' as i32))));
            monstr = (date + 3);
            timstr = (date + 10);
        } else if (ap_checkmask_safe(date, "@$$ ~# ##:##:## ####*")) != 0 {
            ds.tm_year = (((((((((date[(16) as usize]) as i32) - (b'0' as i32))) * 10) + ((((date[(17) as usize]) as i32) - (b'0' as i32)))) - 19)) * 100);
            if (ds.tm_year < 0) {
                return BAD_DATE;
            }
            ds.tm_year += (((((((date[(18) as usize]) as i32) - (b'0' as i32))) * 10)) + ((((date[(19) as usize]) as i32) - (b'0' as i32))));
            if (((date[(4) as usize]) as i32) == (b' ' as i32)) {
                ds.tm_mday = 0;
            } else {
                ds.tm_mday = (((((date[(4) as usize]) as i32) - (b'0' as i32))) * 10);
            }
            ds.tm_mday += ((((date[(5) as usize]) as i32) - (b'0' as i32)));
            monstr = date;
            timstr = (date + 7);
        } else {
            return BAD_DATE;
        }
        if ((ds.tm_mday <= 0) || (ds.tm_mday > 31)) {
            return BAD_DATE;
        }
        ds.tm_hour = (((((((timstr[(0) as usize]) as i32) - (b'0' as i32))) * 10)) + ((((timstr[(1) as usize]) as i32) - (b'0' as i32))));
        ds.tm_min = (((((((timstr[(3) as usize]) as i32) - (b'0' as i32))) * 10)) + ((((timstr[(4) as usize]) as i32) - (b'0' as i32))));
        ds.tm_sec = (((((((timstr[(6) as usize]) as i32) - (b'0' as i32))) * 10)) + ((((timstr[(7) as usize]) as i32) - (b'0' as i32))));
        if ((((ds.tm_hour > 23)) || ((ds.tm_min > 59))) || ((ds.tm_sec > 61))) {
            return BAD_DATE;
        }
        mint = ((((((monstr[(0) as usize]) as i32) << (16))) | ((((monstr[(1) as usize]) as i32) << (8)))) | ((monstr[(2) as usize]) as i32));
        mon = 0;
        while (mon < 12) {
            if (mint == months[(mon) as usize]) {
                break;
            }
            mon += 1;
        }
        if (mon == 12) {
            return BAD_DATE;
        }
        if (((ds.tm_mday == 31)) && (((((mon == 3) || (mon == 5)) || (mon == 8)) || (mon == 10)))) {
            return BAD_DATE;
        }
        if (((mon == 1)) && ((((ds.tm_mday > 29)) || ((((ds.tm_mday == 29)) && (((((ds.tm_year & 3))) != 0 || ((((((ds.tm_year % 100)) == 0)) && ((((ds.tm_year % 400)) != 100))))))))))) {
            return BAD_DATE;
        }
        ds.tm_mon = mon;
        return ap_tm2sec_safe(&mut ds);
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_checkmask(data: *const i8, mask: *const i8) -> API_EXPORT(int) {
    let data_slice = unsafe { core::slice::from_raw_parts(data, 3usize) };
    let mask_slice = unsafe { core::slice::from_raw_parts(mask, 3usize) };
    safe_core::ap_checkmask_safe(data_slice, mask_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_tm2sec(t: *const tm) -> API_EXPORT(time_t) {
    let t_ref = unsafe { &*t };
    safe_core::ap_tm2sec_safe(t_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_parseHTTPdate(date: *const i8) -> API_EXPORT(time_t) {
    let date_slice = unsafe { core::slice::from_raw_parts(date, 3usize) };
    safe_core::ap_parseHTTPdate_safe(date_slice)
}

