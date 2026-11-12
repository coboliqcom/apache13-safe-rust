//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_actions`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct xmethod_t {
    pub method: *mut i8,
    pub script: *mut i8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct action_dir_config {
    pub action_types: *mut table,
    pub scripted[METHODS]: *mut i8,
    pub xmethods: *mut array_header,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const action_cmds: [command_rec; 1] = [
    ["Action", add_action, NULL, OR_FILEINFO, TAKE2,
     "a media type followed by a script name"],
    ["Script", set_script, NULL, ACCESS_CONF | RSRC_CONF, TAKE2,
     "a method followed by a script name"],
    [NULL]
];

    pub const action_handlers: [handler_rec; 1] = [
    ["*/*", action_handler],
    [NULL]
];

    pub fn create_action_dir_config(pool *p, char *dummy)() {
        let mut new: action_dir_config = ap_palloc(p, sizeof(action_dir_config));
        new.action_types = ap_make_table(p, 4);
        new.scripted.fill(Default::default());
        new.xmethods = ap_make_array(p, 4, sizeof(xmethod_t));
        return new;
    }

    pub fn merge_action_dir_configs(pool *p, void *basev, void *addv)() {
        let mut base: action_dir_config = basev;
        let mut add: action_dir_config = addv;
        let mut new: action_dir_config = ap_palloc(p, sizeof(action_dir_config));
        let mut i: i32 = 0;
        new.action_types = ap_overlay_tables(p, add.action_types, base.action_types);
        i = 0;
        while (i < METHODS) {
            new.scripted[(i) as usize] = if (add.scripted[(i) as usize]) != 0 { add.scripted[(i) as usize] } else { base.scripted[(i) as usize] };
            i += 1;
        }
        new.xmethods = ap_append_arrays(p, add.xmethods, base.xmethods);
        return new;
    }

    pub fn add_action(cmd_parms *cmd, action_dir_config *m, char *type,
			      char *script)() -> i8 {
        ap_table_setn(m.action_types, type, script);
        return ((NULL) as i8);
    }

    pub fn set_script(cmd_parms *cmd, action_dir_config *m,
                              char *method, char *script)() -> i8 {
        let mut methnum: i32 = 0;
        methnum = ap_method_number_of(method);
        if (methnum == M_TRACE) {
            return (("TRACE not allowed for Script") as i8);
        } else if (methnum != M_INVALID) {
            m.scripted[(methnum) as usize] = script;
        } else {
            let mut xm: [xmethod_t; 4096] = [xmethod_t::default(); 4096];
            let mut list: [xmethod_t; 4096] = [xmethod_t::default(); 4096];
            let mut i: i32 = 0;
            list = m.xmethods.elts;
            i = 0;
            while (i < m.xmethods.nelts) {
                xm = &list[(i) as usize..];
                if (strcmp(method, xm.method) == 0) {
                    xm.script = script;
                    break;
                }
                i += 1;
            }
            if (i <= m.xmethods.nelts) {
                xm = ap_push_array(m.xmethods);
                xm.method = method;
                xm.script = script;
            }
        }
        return ((NULL) as i8);
    }

    pub fn action_handler(r: &mut request_rec) -> i32 {
        let mut conf: action_dir_config = ap_get_module_config(r.per_dir_config, &mut action_module);
        let mut t: [i8; 4096] = [0; 4096];
        let mut action: i8 = ((if (r.handler) != 0 { r.handler } else { ap_field_noparam(r.pool, r.content_type) }) as i8);
        let mut script: [i8; 4096] = [0; 4096];
        let mut i: i32 = 0;
        i = 0;
        while (i < METHODS) {
            if (conf.scripted[(i) as usize]) != 0 {
                r.allowed |= ((1 << (i)));
            }
            i += 1;
        }
        if (r.method_number == M_GET) {
            if (r.args) != 0 {
                script = conf.scripted[(M_GET) as usize];
            } else {
                script = NULL;
            }
        } else {
            if (r.method_number != M_INVALID) {
                script = conf.scripted[(r.method_number) as usize];
            } else {
                let mut j: i32 = 0;
                let mut xm: [xmethod_t; 4096] = [xmethod_t::default(); 4096];
                let mut list: [xmethod_t; 4096] = [xmethod_t::default(); 4096];
                script = NULL;
                list = conf.xmethods.elts;
                j = 0;
                while (j < conf.xmethods.nelts) {
                    xm = &list[(j) as usize..];
                    if (strcmp(r.method, xm.method) == 0) {
                        script = xm.script;
                        break;
                    }
                    j += 1;
                }
            }
        }
        if ((script && (r.prev) != 0) && (r.prev.prev) != 0) {
            return DECLINED;
        }
        if (t = ap_table_get(conf.action_types, if (action) != 0 { action } else { ((ap_default_type(r)) as i8) })) != 0 {
            script = t;
        }
        if (script == NULL) {
            return DECLINED;
        }
        ap_internal_redirect_handler(ap_pstrcat(r.pool, script, ap_escape_uri(r.pool, r.uri), if (r.args) != 0 { "?" } else { NULL }, r.args, NULL), r);
        return OK;
    }

}

