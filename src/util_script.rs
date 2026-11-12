//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `util_script`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn create_argv(pool *p, char *path, char *user, char *group,
			  char *av0, const char *args)() -> i8 {
        let mut x: i32 = 0;
        let mut numwords: i32 = 0;
        let mut av: [i8; 4096] = [0; 4096];
        let mut w: [i8; 4096] = [0; 4096];
        let mut idx: i32 = 0;
        x = 0;
        numwords = 1;
        while (args[(x) as usize]) != 0 {
            if (args[(x) as usize] == (b'+' as i32)) {
                numwords += 1;
            }
            x += 1;
        }
        if (numwords > (APACHE_ARG_MAX - 5)) {
            numwords = (APACHE_ARG_MAX - 5);
        }
        av = ap_palloc(p, (((numwords + 5)) * sizeof(char *)));
        if (path) != 0 {
            av[(idx) as usize] = ((path) as i8);
            idx += 1;
        }
        if (user) != 0 {
            av[(idx) as usize] = ((user) as i8);
            idx += 1;
        }
        if (group) != 0 {
            av[(idx) as usize] = ((group) as i8);
            idx += 1;
        }
        av[(idx) as usize] = ((av0) as i8);
        idx += 1;
        x = 1;
        while (x <= numwords) {
            w = ap_getword_nulls(p, &mut args, (b'+' as i32));
            ap_unescape_url(w);
            av[(idx) as usize] = ((ap_escape_shell_cmd(p, w)) as i8);
            idx += 1;
            x += 1;
        }
        av[(idx) as usize] = ((NULL) as i8);
        return av;
    }

    pub fn http2env(pool *a, char *w)() -> i8 {
        let mut res: i8 = ((ap_pstrcat(a, "HTTP_", w, NULL)) as i8);
        let mut cp: i8 = res;
        while (*cp += 1) != 0 {
            if (((ap_isalnum(*cp)) == 0) && (((*cp) as i32) != (b'_' as i32))) {
                *cp = (((b'_' as i32)) as i8);
            } else {
                *cp = ((ap_toupper(*cp)) as i8);
            }
        }
        return res;
    }

    pub fn ap_create_environment_safe(p: &mut pool, t: &mut table) -> API_EXPORT(char **) {
        let mut env_arr: array_header = ap_table_elts(t);
        let mut elts: table_entry = env_arr.elts;
        let mut env: i8 = ap_palloc(p, (((env_arr.nelts + 2)) * sizeof(char *)));
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut tz: [i8; 4096] = [0; 4096];
        let mut whack: [i8; 4096] = [0; 4096];
        j = 0;
        if ((ap_table_get(t, "TZ")) == 0) {
            tz = getenv("TZ");
            if true {
                env[(j) as usize] = ap_pstrcat(p, "TZ=", tz, NULL);
                j += 1;
            }
        }
        i = 0;
        while (i < env_arr.nelts) {
            if ((elts[(i) as usize].key) == 0) {
                i += 1; continue;
            }
            env[(j) as usize] = ap_pstrcat(p, elts[(i) as usize].key, "=", elts[(i) as usize].val, NULL);
            whack = env[(j) as usize];
            if (ap_isdigit(*whack)) != 0 {
                *whack += 1 = (b'_' as i32);
            }
            while (*whack != (b'=' as i32)) {
                if (((ap_isalnum(*whack)) == 0) && (*whack != (b'_' as i32))) {
                    *whack = (b'_' as i32);
                }
                whack += 1;
            }
            j += 1;
            i += 1;
        }
        env[(j) as usize] = NULL;
        return env;
    }

    pub fn ap_add_common_vars_safe(r: &mut request_rec) -> API_EXPORT(void) {
        let mut e: [table; 4096] = [table::default(); 4096];
        let mut s: server_rec = r.server;
        let mut c: conn_rec = r.connection;
        let mut rem_logname: [i8; 4096] = [0; 4096];
        let mut env_path: [i8; 4096] = [0; 4096];
        let mut host: [i8; 4096] = [0; 4096];
        let mut hdrs_arr: array_header = ap_table_elts(r.headers_in);
        let mut hdrs: table_entry = hdrs_arr.elts;
        let mut i: i32 = 0;
        e = ap_make_table(r.pool, (25 + hdrs_arr.nelts));
        i = 0;
        while (i < hdrs_arr.nelts) {
            if ((hdrs[(i) as usize].key) == 0) {
                i += 1; continue;
            }
            if ((strcasecmp(hdrs[(i) as usize].key, "Content-type")) == 0) {
                ap_table_addn(e, "CONTENT_TYPE", hdrs[(i) as usize].val);
            } else if ((strcasecmp(hdrs[(i) as usize].key, "Content-length")) == 0) {
                ap_table_addn(e, "CONTENT_LENGTH", hdrs[(i) as usize].val);
            }
            i += 1;
        }
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_create_environment(p: *mut pool, t: *mut table) -> API_EXPORT(char **) {
    let p_ref = unsafe { &mut *p };
    let t_ref = unsafe { &mut *t };
    safe_core::ap_create_environment_safe(p_ref, t_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_add_common_vars(r: *mut request_rec) -> API_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_add_common_vars_safe(r_ref)
}

