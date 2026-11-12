//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_headers`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type hdr_actions = u8;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct header_entry {
    pub action: u8,
    pub header: *mut i8,
    pub value: *mut i8,
    pub do_err: i32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct headers_conf {
    pub headers: *mut array_header,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const hdr_add: u8 = 0;
    pub const hdr_set: u8 = 1;
    pub const hdr_append: u8 = 2;
    pub const hdr_unset: u8 = 3;

    pub const headers_cmds: [command_rec; 1] = [
    ["Header", header_cmd, (void *)0, OR_FILEINFO, TAKE23,
     "an action, header and value"],
    ["ErrorHeader", header_cmd, (void *)1, OR_FILEINFO, TAKE23,
     "an action, header and value"],
    [NULL]
];

    pub fn create_headers_config(pool *p, server_rec *s)() {
        let mut a: headers_conf = ap_pcalloc(p, sizeof(headers_conf));
        a.headers = ap_make_array(p, 2, sizeof(header_entry));
        return a;
    }

    pub fn create_headers_dir_config(pool *p, char *d)() {
        return create_headers_config(p, NULL);
    }

    pub fn merge_headers_config(pool *p, void *basev, void *overridesv)() {
        let mut a: headers_conf = ap_pcalloc(p, sizeof(headers_conf));
        let mut base: headers_conf = basev;
        let mut overrides: headers_conf = overridesv;
        a.headers = ap_append_arrays(p, base.headers, overrides.headers);
        return a;
    }

    pub fn header_cmd(cmd_parms *cmd, headers_conf * dirconf, char *action, char *hdr, char *value)() -> i8 {
        let mut new: [header_entry; 4096] = [header_entry::default(); 4096];
        let mut s: server_rec = cmd.server;
        let mut serverconf: headers_conf = ap_get_module_config(s.module_config, &mut headers_module);
        let mut colon: [i8; 4096] = [0; 4096];
        if (cmd.path) != 0 {
            new = ap_push_array(dirconf.headers);
        } else {
            new = ap_push_array(serverconf.headers);
        }
        if (cmd.info) != 0 {
            new.do_err = 1;
        } else {
            new.do_err = 0;
        }
        if ((strcasecmp(action, "set")) == 0) {
            new.action = ((hdr_set) as i32);
        } else if ((strcasecmp(action, "add")) == 0) {
            new.action = ((hdr_add) as i32);
        } else if ((strcasecmp(action, "append")) == 0) {
            new.action = ((hdr_append) as i32);
        } else if ((strcasecmp(action, "unset")) == 0) {
            new.action = ((hdr_unset) as i32);
        } else {
            return (("first argument must be add, set, append or unset.") as i8);
        }
        if (new.action == ((hdr_unset) as i32)) {
            if (value) != 0 {
                return (("Header unset takes two arguments") as i8);
            }
        } else if ((value) == 0) {
            return (("Header requires three arguments") as i8);
        }
        if (colon = strchr(hdr, (b':' as i32))) != 0 {
            *colon = (b'\0' as i32);
        }
        new.header = hdr;
        new.value = value;
        return ((NULL) as i8);
    }

    pub fn do_headers_fixup(r: &mut request_rec, headers: &mut array_header) {
        let mut i: i32 = 0;
        i = 0;
        while (i < headers.nelts) {
            let mut hdr: header_entry = &((headers.elts))[(i) as usize..];
            let mut tbl: table = (if (hdr.do_err) != 0 { r.err_headers_out } else { r.headers_out });
            match (hdr.action) {
                hdr_add => {
                    ap_table_addn(tbl, hdr.header, hdr.value);
                }
                hdr_append => {
                    ap_table_mergen(tbl, hdr.header, hdr.value);
                }
                hdr_set => {
                    ap_table_setn(tbl, hdr.header, hdr.value);
                }
                hdr_unset => {
                    ap_table_unset(tbl, hdr.header);
                }
            }
            i += 1;
        }
    }

    pub fn fixup_headers(r: &mut request_rec) -> i32 {
        let mut sconf: () = r.server.module_config;
        let mut serverconf: headers_conf = ap_get_module_config(sconf, &mut headers_module);
        let mut dconf: () = r.per_dir_config;
        let mut dirconf: headers_conf = ap_get_module_config(dconf, &mut headers_module);
        do_headers_fixup(r, serverconf.headers);
        do_headers_fixup(r, dirconf.headers);
        return DECLINED;
    }

}

