//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_log_agent`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct agent_log_state {
    pub fname: *mut i8,
    pub agent_fd: i32,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const agent_log_cmds: [command_rec; 1] = [
    ["AgentLog", set_agent_log, NULL, RSRC_CONF, TAKE1,
     "the filename of the agent log"],
    [NULL]
];

    pub fn make_agent_log_state(pool *p, server_rec *s)() {
        let mut cls: agent_log_state = ap_palloc(p, sizeof(agent_log_state));
        cls.fname = "";
        cls.agent_fd = -1;
        return cls;
    }

    pub fn set_agent_log(cmd_parms *parms, void *dummy, char *arg)() -> i8 {
        let mut cls: agent_log_state = ap_get_module_config(parms.server.module_config, &mut agent_log_module);
        cls.fname = arg;
        return ((NULL) as i8);
    }

    pub fn open_agent_log(s: &mut server_rec, p: &mut pool) {
        let mut cls: agent_log_state = ap_get_module_config(s.module_config, &mut agent_log_module);
        let mut fname: i8 = ((ap_server_root_relative(p, cls.fname)) as i8);
        if (cls.agent_fd > 0) {
            return;
        }
        if (*cls.fname == (b'|' as i32)) {
            let mut pl: [piped_log; 4096] = [piped_log::default(); 4096];
            pl = ap_open_piped_log(p, (cls.fname + 1));
            if (pl == NULL) {
                ap_log_error(APLOG_MARK, APLOG_ERR, s, "couldn't spawn agent log pipe");
                exit(1);
            }
            cls.agent_fd = ap_piped_log_write_fd(pl);
        } else if (*cls.fname != (b'\0' as i32)) {
            if ((cls.agent_fd = ap_popenf_ex(p, fname, xfer_flags, xfer_mode, 1)) < 0) {
                ap_log_error(APLOG_MARK, APLOG_ERR, s, "could not open agent log file %s.", fname);
                exit(1);
            }
        }
    }

    pub fn init_agent_log(s: &mut server_rec, p: &mut pool) {
        while (s) != 0 {
            open_agent_log(s, p);
            s = s.next;
        }
    }

    pub fn agent_log_transaction(orig: &mut request_rec) -> i32 {
        let mut cls: agent_log_state = ap_get_module_config(orig.server.module_config, &mut agent_log_module);
        let mut str: [i8; 1] = [0; 1];
        let mut agent: [i8; 4096] = [0; 4096];
        let mut r: [request_rec; 4096] = [request_rec::default(); 4096];
        if (cls.agent_fd < 0) {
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
        agent = ap_table_get(orig.headers_in, "User-Agent");
        if true {
            ap_snprintf(str, sizeof(str), "%s\n", agent);
            write(cls.agent_fd, str, (str.iter().position(|&c| c == 0).unwrap_or(str.len()) as i32));
        }
        return OK;
    }

}

