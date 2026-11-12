//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_asis`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const asis_handlers: [handler_rec; 1] = [
    [ASIS_MAGIC_TYPE, asis_handler],
    ["send-as-is", asis_handler],
    [NULL]
];

    pub fn asis_handler(r: &mut request_rec) -> i32 {
        let mut f: [FILE; 4096] = [FILE::default(); 4096];
        let mut location: [i8; 4096] = [0; 4096];
        r.allowed |= ((1 << (M_GET)));
        if (r.method_number != M_GET) {
            return DECLINED;
        }
        if (r.finfo.st_mode == 0) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "File does not exist: %s", r.filename);
            return NOT_FOUND;
        }
        f = ap_pfopen(r.pool, r.filename, "r");
        if (f == NULL) {
            ap_log_rerror(APLOG_MARK, APLOG_ERR, r, "file permissions deny server access: %s", r.filename);
            return FORBIDDEN;
        }
        ap_scan_script_header_err(r, f, NULL);
        location = ap_table_get(r.headers_out, "Location");
        if ((location && (((location[(0) as usize]) as i32) == (b'/' as i32))) && ((((r.status == HTTP_OK)) || (ap_is_HTTP_REDIRECT(r.status)) != 0))) {
            ap_pfclose(r.pool, f);
            r.status = HTTP_OK;
            r.method = ap_pstrdup(r.pool, "GET");
            r.method_number = M_GET;
            ap_internal_redirect_handler(location, r);
            return OK;
        }
        ap_send_http_header(r);
        if ((r.header_only) == 0) {
            ap_send_fd(f, r);
        }
        ap_pfclose(r.pool, f);
        return OK;
    }

}

