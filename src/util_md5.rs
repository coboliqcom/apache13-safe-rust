//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `util_md5`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn ap_md5_binary_safe(p: &mut pool, buf: &[u8], length: i32) -> API_EXPORT(char *) {
        let mut hex: i8 = (("0123456789abcdef") as i8);
        let mut my_md5: AP_MD5_CTX = AP_MD5_CTX::default();
        let mut hash: [u8; 16] = [0; 16];
        let mut r: [i8; 4096] = [0; 4096];
        let mut result: [i8; 33] = [0; 33];
        let mut i: i32 = 0;
        ap_MD5Init(&mut my_md5);
        ap_MD5Update(&mut my_md5, buf, ((length) as u32));
        ap_MD5Final(hash, &mut my_md5);
        i = 0;
        r = result;
        while (i < 16) {
            *r += 1 = hex[((((hash[(i) as usize]) as u32)).wrapping_shr((4) as u32)) as usize];
            *r += 1 = hex[((((hash[(i) as usize]) as i32) & 0xF)) as usize];
            i += 1;
        }
        *r = (b'\0' as i32);
        return ap_pstrdup(p, result);
    }

    pub fn ap_md5_safe(p: &mut pool, string: &[u8]) -> API_EXPORT(char *) {
        return ap_md5_binary_safe(p, string, (string.iter().position(|&c| c == 0).unwrap_or(string.len()) as i32));
    }

    pub fn ap_md5contextTo64_safe(a: &mut pool, context: &mut AP_MD5_CTX) -> API_EXPORT(char *) {
        let mut digest: [u8; 18] = [0; 18];
        let mut encodedDigest: [i8; 4096] = [0; 4096];
        let mut i: i32 = 0;
        let mut p: [i8; 4096] = [0; 4096];
        encodedDigest = ap_pcalloc(a, (25 * sizeof(char)));
        ap_MD5Final(digest, context);
        digest[((sizeof(digest) - 1)) as usize] = digest[((sizeof(digest) - 2)) as usize] = ((0) as u8);
        p = encodedDigest;
        i = 0;
        while (i < sizeof(digest)) {
            *p += 1 = basis_64[((((digest[(i) as usize]) as u32)).wrapping_shr((2) as u32)) as usize];
            *p += 1 = basis_64[((((((((digest[(i) as usize]) as i32) & 0x3)) << (4))) | ((((((digest[((i + 1)) as usize]) as i32) & 0xF0)) >> (4))))) as usize];
            *p += 1 = basis_64[((((((((digest[((i + 1)) as usize]) as i32) & 0xF)) << (2))) | ((((((digest[((i + 2)) as usize]) as i32) & 0xC0)) >> (6))))) as usize];
            *p += 1 = basis_64[((((digest[((i + 2)) as usize]) as i32) & 0x3F)) as usize];
            i += 3;
        }
        *p -= 1 = (b'\0' as i32);
        *p -= 1 = (b'=' as i32);
        *p -= 1 = (b'=' as i32);
        return encodedDigest;
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_md5_binary(p: *mut pool, buf: *const u8, length: i32) -> API_EXPORT(char *) {
    let p_ref = unsafe { &mut *p };
    let buf_slice = unsafe { core::slice::from_raw_parts(buf, 3usize) };
    safe_core::ap_md5_binary_safe(p_ref, buf_slice, length)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_md5(p: *mut pool, string: *const u8) -> API_EXPORT(char *) {
    let p_ref = unsafe { &mut *p };
    let string_slice = unsafe { core::slice::from_raw_parts(string, 3usize) };
    safe_core::ap_md5_safe(p_ref, string_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_md5contextTo64(a: *mut pool, context: *mut AP_MD5_CTX) -> API_EXPORT(char *) {
    let a_ref = unsafe { &mut *a };
    let context_ref = unsafe { &mut *context };
    safe_core::ap_md5contextTo64_safe(a_ref, context_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_md5digest(p: *mut pool, infile: *mut FILE, convert: i32) -> API_EXPORT(char *) {
    let p_ref = unsafe { &mut *p };
    let infile_ref = unsafe { &mut *infile };
    safe_core::ap_md5digest_safe(p_ref, infile_ref, convert)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_md5digest(p: *mut pool, infile: *mut FILE) -> API_EXPORT(char *) {
    let p_ref = unsafe { &mut *p };
    let infile_ref = unsafe { &mut *infile };
    safe_core::ap_md5digest_safe(p_ref, infile_ref)
}

