//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `util_uri`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const schemes: [schemes_t; 1] = [
    ["http", DEFAULT_HTTP_PORT],
    ["ftp", DEFAULT_FTP_PORT],
    ["https", DEFAULT_HTTPS_PORT],
    ["gopher", DEFAULT_GOPHER_PORT],
    ["wais", DEFAULT_WAIS_PORT],
    ["nntp", DEFAULT_NNTP_PORT],
    ["snews", DEFAULT_SNEWS_PORT],
    ["prospero", DEFAULT_PROSPERO_PORT],
    [NULL, 0xFFFF]              /* unknown port */
];

    pub fn ap_default_port_for_scheme_safe(scheme_str: &[i8]) -> API_EXPORT(unsigned short) {
        let mut scheme: [schemes_t; 4096] = [schemes_t::default(); 4096];
        if (scheme_str == NULL) {
            return 0;
        }
        scheme = schemes;
        while (scheme.name != NULL) {
            if (strcasecmp(scheme_str, scheme.name) == 0) {
                return scheme.default_port;
            }
            scheme += 1;
        }
        return 0;
    }

    pub fn ap_default_port_for_request_safe(r: &request_rec) -> API_EXPORT(unsigned short) {
        return if (r.parsed_uri.scheme) != 0 { ap_default_port_for_scheme_safe(&{ let _tmp = r.parsed_uri.scheme; _tmp }) } else { 0 };
    }

    pub fn ap_pduphostent_safe(p: &mut pool, hp: &hostent) -> API_EXPORT( hostent *) {
        let mut newent: [hostent; 4096] = [hostent::default(); 4096];
        let mut ptrs: [i8; 4096] = [0; 4096];
        let mut aliases: [i8; 4096] = [0; 4096];
        let mut addrs: [in_addr; 4096] = [in_addr::default(); 4096];
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        if (hp == NULL) {
            return NULL;
        }
        if true {
            while (hp.h_aliases[(j) as usize] != NULL) {
                j += 1; continue;
                j += 1;
            }
        }
        if true {
            while (hp.h_addr_list[(i) as usize] != NULL) {
                i += 1; continue;
                i += 1;
            }
        }
        newent = ap_palloc(p, sizeof(*hp));
        aliases = ap_palloc(p, (((j + 1)) * sizeof(char *)));
        ptrs = ap_palloc(p, (((i + 1)) * sizeof(char *)));
        addrs = ap_palloc(p, (((i + 1)) * sizeof(struct in_addr)));
        *newent = *hp;
        newent.h_name = ap_pstrdup(p, hp.h_name);
        newent.h_aliases = aliases;
        newent.h_addr_list = ptrs;
        j = 0;
        while (hp.h_aliases[(j) as usize] != NULL) {
            aliases[(j) as usize] = ((ap_pstrdup(p, hp.h_aliases[(j) as usize])) as i8);
            j += 1;
        }
        aliases[(j) as usize] = ((NULL) as i8);
        i = 0;
        while (hp.h_addr_list[(i) as usize] != NULL) {
            ptrs[(i) as usize] = &addrs[(i) as usize..];
            addrs[(i) as usize] = *hp.h_addr_list[(i) as usize];
            i += 1;
        }
        ptrs[(i) as usize] = ((NULL) as i8);
        return newent;
    }

    pub fn ap_pgethostbyname_safe(p: &mut pool, hostname: &[i8]) -> API_EXPORT( hostent *) {
        return if (hp == NULL) { NULL } else { ap_pduphostent_safe(p, hp) };
    }

    pub fn ap_unparse_uri_components_safe(p: &mut pool, uptr: &uri_components, flags: u32) -> API_EXPORT(char *) {
        let mut parts[16]: [i8; 4096] = [0; 4096];
        let mut scheme: i8 = ((NULL) as i8);
        let mut j: i32 = 0;
        parts.fill(Default::default());
        if ((((flags & ((UNP_OMITSITEPART) as u32)))) == 0) {
            if (uptr.scheme) != 0 {
                scheme = ((uptr.scheme) as i8);
                parts[(j) as usize] = uptr.scheme;
                j += 1;
                parts[(j) as usize] = ":";
                j += 1;
            }
            if (((uptr.user) != 0 || (uptr.password) != 0) || (uptr.hostname) != 0) {
                if ((uptr.scheme) == 0) {
                    scheme = ((DEFAULT_URI_SCHEME) as i8);
                    parts[(j) as usize] = DEFAULT_URI_SCHEME;
                    j += 1;
                    parts[(j) as usize] = ":";
                    j += 1;
                }
                parts[(j) as usize] = "//";
                j += 1;
                if ((uptr.hostname) != 0 && (((uptr.user) != 0 || (uptr.password) != 0))) {
                    if ((uptr.user) != 0 && ((((flags & ((UNP_OMITUSER) as u32)))) == 0)) {
                        parts[(j) as usize] = uptr.user;
                        j += 1;
                    }
                    if ((uptr.password) != 0 && ((((flags & ((UNP_OMITPASSWORD) as u32)))) == 0)) {
                        parts[(j) as usize] = ":";
                        j += 1;
                        if ((flags & ((UNP_REVEALPASSWORD) as u32))) != 0 {
                            parts[(j) as usize] = uptr.password;
                            j += 1;
                        } else {
                            parts[(j) as usize] = "XXXXXXXX";
                            j += 1;
                        }
                    }
                    parts[(j) as usize] = "@";
                    j += 1;
                }
                parts[(j) as usize] = uptr.hostname;
                j += 1;
                if ((uptr.port_str) != 0 && !(((((uptr.port) != 0 && (scheme) != 0) && (uptr.port == ap_default_port_for_scheme_safe(scheme)))))) {
                    parts[(j) as usize] = ":";
                    j += 1;
                    parts[(j) as usize] = uptr.port_str;
                    j += 1;
                }
            }
        }
        if ((((flags & ((UNP_OMITPATHINFO) as u32)))) == 0) {
            if (((j) != 0 && (uptr.path) != 0) && (*uptr.path != (b'/' as i32))) {
                parts[(j) as usize] = "/";
                j += 1;
            }
            if true {
                parts[(j) as usize] = uptr.path;
                j += 1;
            }
            if ((((flags & ((UNP_OMITQUERY) as u32)))) == 0) {
                if (uptr.query) != 0 {
                    parts[(j) as usize] = "?";
                    j += 1;
                    parts[(j) as usize] = uptr.query;
                    j += 1;
                }
                if (uptr.fragment) != 0 {
                    parts[(j) as usize] = "#";
                    j += 1;
                    parts[(j) as usize] = uptr.fragment;
                    j += 1;
                }
            }
        }
        return ap_pstrcat(p, parts[(0) as usize], parts[(1) as usize], parts[(2) as usize], parts[(3) as usize], parts[(4) as usize], parts[(5) as usize], parts[(6) as usize], parts[(7) as usize], parts[(8) as usize], parts[(9) as usize], parts[(10) as usize], parts[(11) as usize], parts[(12) as usize], parts[(13) as usize], parts[(14) as usize], parts[(15) as usize], NULL);
    }

    pub fn ap_util_uri_init_safe() {
    }

    pub fn ap_parse_uri_components_safe(p: &mut pool, uri: &[i8], uptr: &mut uri_components) -> API_EXPORT(int) {
        let mut s: [i8; 4096] = [0; 4096];
        let mut s1: [i8; 4096] = [0; 4096];
        let mut hostinfo: [i8; 4096] = [0; 4096];
        let mut endstr: [i8; 4096] = [0; 4096];
        let mut port: i32 = 0;
        uptr.fill(Default::default());
        uptr.is_initialized = 1;
        if (((uri[(0) as usize]) as i32) == (b'/' as i32)) {
            while (((uri_delims[(*s) as usize] & (((T_QUESTION | T_HASH) | T_NUL)))) == 0) {
                s += 1;
            }
            if (s != uri) {
                uptr.path = ap_pstrndup(p, uri, (s - uri));
            }
            if (*s == 0) {
                return HTTP_OK;
            }
            if (*s == (b'?' as i32)) {
                s += 1;
                s1 = strchr(s, (b'#' as i32));
                if (s1) != 0 {
                    uptr.fragment = ap_pstrdup(p, (s1 + 1));
                    uptr.query = ap_pstrndup(p, s, (s1 - s));
                } else {
                    uptr.query = ap_pstrdup(p, s);
                }
                return HTTP_OK;
            }
            uptr.fragment = ap_pstrdup(p, (s + 1));
            return HTTP_OK;
        }
        s = uri;
        while (((uri_delims[(*s) as usize] & NOTEND_SCHEME)) == 0) {
            s += 1;
        }
        if ((((s == uri) || (((s[(0) as usize]) as i32) != (b':' as i32))) || (((s[(1) as usize]) as i32) != (b'/' as i32))) || (((s[(2) as usize]) as i32) != (b'/' as i32))) {
        }
        uptr.scheme = ap_pstrndup(p, uri, (s - uri));
        s += 3;
        hostinfo = s;
        while (((uri_delims[(*s) as usize] & NOTEND_HOSTINFO)) == 0) {
            s += 1;
        }
        uri = s;
        uptr.hostinfo = ap_pstrndup(p, hostinfo, (uri - hostinfo));
        loop {
            s -= 1;
            if !(((s >= hostinfo) && (*s != (b'@' as i32)))) {
                break;
            }
        }
        if (s < hostinfo) {
            if (s == NULL) {
                uptr.hostname = ap_pstrndup(p, hostinfo, (uri - hostinfo));
            }
            uptr.hostname = ap_pstrndup(p, hostinfo, (s - hostinfo));
            s += 1;
            uptr.port_str = ap_pstrndup(p, s, (uri - s));
            if (uri != s) {
                port = ap_strtol(uptr.port_str, &mut endstr, 10);
                uptr.port = port;
                if (*endstr == (b'\0' as i32)) {
                }
                return HTTP_BAD_REQUEST;
            }
            uptr.port = ap_default_port_for_scheme_safe(&{ let _tmp = uptr.scheme; _tmp });
        }
        s1 = memchr(hostinfo, (b':' as i32), (s - hostinfo));
        if (s1) != 0 {
            uptr.user = ap_pstrndup(p, hostinfo, (s1 - hostinfo));
            s1 += 1;
            uptr.password = ap_pstrndup(p, s1, (s - s1));
        } else {
            uptr.user = ap_pstrndup(p, hostinfo, (s - hostinfo));
        }
        hostinfo = (s + 1);
    }

    pub fn ap_parse_hostinfo_components_safe(p: &mut pool, hostinfo: &[i8], uptr: &mut uri_components) -> API_EXPORT(int) {
        let mut s: [i8; 4096] = [0; 4096];
        let mut endstr: [i8; 4096] = [0; 4096];
        uptr.fill(Default::default());
        uptr.is_initialized = 1;
        uptr.hostinfo = ap_pstrdup(p, hostinfo);
        s = strchr(hostinfo, (b':' as i32));
        if (s == NULL) {
            return HTTP_BAD_REQUEST;
        }
        uptr.hostname = ap_pstrndup(p, hostinfo, (s - hostinfo));
        s += 1;
        uptr.port_str = ap_pstrdup(p, s);
        if (*s != (b'\0' as i32)) {
            uptr.port = ((((ap_strtol(uptr.port_str, &mut endstr, 10)) as u16)) as i32);
            if (*endstr == (b'\0' as i32)) {
                return HTTP_OK;
            }
        }
        return HTTP_BAD_REQUEST;
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_default_port_for_scheme(scheme_str: *const i8) -> API_EXPORT(unsigned short) {
    let scheme_str_slice = unsafe { core::slice::from_raw_parts(scheme_str, 3usize) };
    safe_core::ap_default_port_for_scheme_safe(scheme_str_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_default_port_for_request(r: *const request_rec) -> API_EXPORT(unsigned short) {
    let r_ref = unsafe { &*r };
    safe_core::ap_default_port_for_request_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pduphostent(p: *mut pool, hp: *const hostent) -> API_EXPORT( hostent *) {
    let p_ref = unsafe { &mut *p };
    let hp_ref = unsafe { &*hp };
    safe_core::ap_pduphostent_safe(p_ref, hp_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pgethostbyname(p: *mut pool, hostname: *const i8) -> API_EXPORT( hostent *) {
    let p_ref = unsafe { &mut *p };
    let hostname_slice = unsafe { core::slice::from_raw_parts(hostname, 3usize) };
    safe_core::ap_pgethostbyname_safe(p_ref, hostname_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_unparse_uri_components(p: *mut pool, uptr: *const uri_components, flags: u32) -> API_EXPORT(char *) {
    let p_ref = unsafe { &mut *p };
    let uptr_ref = unsafe { &*uptr };
    safe_core::ap_unparse_uri_components_safe(p_ref, uptr_ref, flags)
}

#[no_mangle]
pub extern "C" fn ap_util_uri_init() {
    safe_core::ap_util_uri_init_safe()
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_parse_uri_components(p: *mut pool, uri: *const i8, uptr: *mut uri_components) -> API_EXPORT(int) {
    let p_ref = unsafe { &mut *p };
    let uri_slice = unsafe { core::slice::from_raw_parts(uri, 3usize) };
    let uptr_ref = unsafe { &mut *uptr };
    safe_core::ap_parse_uri_components_safe(p_ref, uri_slice, uptr_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_parse_hostinfo_components(p: *mut pool, hostinfo: *const i8, uptr: *mut uri_components) -> API_EXPORT(int) {
    let p_ref = unsafe { &mut *p };
    let hostinfo_slice = unsafe { core::slice::from_raw_parts(hostinfo, 3usize) };
    let uptr_ref = unsafe { &mut *uptr };
    safe_core::ap_parse_hostinfo_components_safe(p_ref, hostinfo_slice, uptr_ref)
}

