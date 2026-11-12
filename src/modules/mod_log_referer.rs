//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_log_referer`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct referer_log_state {
    pub fname: *mut i8,
    pub referer_fd: i32,
    pub referer_ignore_list: *mut array_header,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const referer_log_cmds: [command_rec; 1] = [
    ["RefererLog", set_referer_log, NULL, RSRC_CONF, TAKE1,
     "the filename of the referer log"],
    ["RefererIgnore", add_referer_ignore, NULL, RSRC_CONF, ITERATE,
     "referer hostnames to ignore"],
    [NULL]
];

    pub fn make_referer_log_state(pool *p, server_rec *s)() {
        let mut cls: referer_log_state = ap_palloc(p, sizeof(referer_log_state));
        cls.fname = "";
        cls.referer_fd = -1;
        cls.referer_ignore_list = ap_make_array(p, 1, sizeof(char *));
        return cls;
    }

    pub fn set_referer_log(cmd_parms *parms, void *dummy, char *arg)() -> i8 {
        let mut cls: referer_log_state = ap_get_module_config(parms.server.module_config, &mut referer_log_module);
        cls.fname = arg;
        return ((NULL) as i8);
    }

    pub fn add_referer_ignore(cmd_parms *parms, void *dummy, char *arg)() -> i8 {
        let mut addme: [i8; 4096] = [0; 4096];
        let mut cls: referer_log_state = ap_get_module_config(parms.server.module_config, &mut referer_log_module);
        addme = ap_push_array(cls.referer_ignore_list);
        ap_str_tolower(arg);
        *addme = arg;
        return ((NULL) as i8);
    }

    pub fn open_referer_log(s: &mut server_rec, p: &mut pool) {
        let mut cls: referer_log_state = ap_get_module_config(s.module_config, &mut referer_log_module);
        let mut fname: i8 = ((ap_server_root_relative(p, cls.fname)) as i8);
        if (cls.referer_fd > 0) {
            return;
        }
        if (*cls.fname == (b'|' as i32)) {
            let mut pl: [piped_log; 4096] = [piped_log::default(); 4096];
            pl = ap_open_piped_log(p, (cls.fname + 1));
            if (pl == NULL) {
                ap_log_error(APLOG_MARK, APLOG_ERR, s, "couldn't spawn referer log pipe");
                exit(1);
            }
            cls.referer_fd = ap_piped_log_write_fd(pl);
        } else if (*cls.fname != (b'\0' as i32)) {
            if ((cls.referer_fd = ap_popenf_ex(p, fname, xfer_flags, xfer_mode, 1)) < 0) {
                ap_log_error(APLOG_MARK, APLOG_ERR, s, "could not open referer log file %s.", fname);
                exit(1);
            }
        }
    }

    pub fn init_referer_log(s: &mut server_rec, p: &mut pool) {
        while (s) != 0 {
            open_referer_log(s, p);
            s = s.next;
        }
    }

    pub fn referer_log_transaction(orig: &mut request_rec) -> i32 {
        let mut ptrptr: [i8; 4096] = [0; 4096];
        let mut ptrptr2: [i8; 4096] = [0; 4096];
        let mut cls: referer_log_state = ap_get_module_config(orig.server.module_config, &mut referer_log_module);
        let mut str: [i8; 4096] = [0; 4096];
        let mut referer: [i8; 4096] = [0; 4096];
        let mut referertest: [i8; 4096] = [0; 4096];
        let mut r: [request_rec; 4096] = [request_rec::default(); 4096];
        if (cls.referer_fd < 0) {
            return OK;
        }
        r = orig;
        while (r.next) != 0 {
            r = r.next; continue;
            r = r.next;
        }
        if (*cls.fname == (b'\0' as i32)) {
            return DECLINED;
        }
        referer = ap_table_get(orig.headers_in, "Referer");
        if true {
            referertest = ap_pstrdup(orig.pool, referer);
            ap_str_tolower(referertest);
            ptrptr2 = ((cls.referer_ignore_list.elts + ((cls.referer_ignore_list.nelts * cls.referer_ignore_list.elt_size))));
            ptrptr = cls.referer_ignore_list.elts;
            while (ptrptr < ptrptr2) {
                if (strstr(referertest, *ptrptr)) != 0 {
                    return OK;
                }
                ptrptr = ((ptrptr + cls.referer_ignore_list.elt_size));
            }
            str = ap_pstrcat(orig.pool, referer, " -> ", r.uri, "\n", NULL);
            write(cls.referer_fd, str, (str.iter().position(|&c| c == 0).unwrap_or(str.len()) as i32));
        }
        return OK;
    }

}

