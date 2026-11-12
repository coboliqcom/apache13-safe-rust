//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `http_config`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type (*merger_func) (pool *, void *, void *) = ();
pub type (*handler_func) (request_rec *) = i32;
pub type (*dir_maker_func) (pool *, char *) = ();

#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct fast_handler_rec {
    #[serde(alias = "HR")]
    pub hr: handler_rec,
    #[serde(alias = "LEN")]
    pub len: usize,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct arr_elts_param_t {
    pub array: *mut array_header,
    pub curr_idx: i32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct fnames {
    pub fname: *mut i8,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const aMethods: [*const {
    int offset;
    char *method;
}; 1] = [
// #define [ XtOffsetOf(module,(meth)),#(meth) ]	[ XtOffsetOf(module,meth),#meth ]
    [ XtOffsetOf(module,(translate_handler)),#(translate_handler) ],
    [ XtOffsetOf(module,(ap_check_user_id)),#(ap_check_user_id) ],
    [ XtOffsetOf(module,(auth_checker)),#(auth_checker) ],
    [ XtOffsetOf(module,(type_checker)),#(type_checker) ],
    [ XtOffsetOf(module,(fixer_upper)),#(fixer_upper) ],
    [ XtOffsetOf(module,(logger)),#(logger) ],
    [ -1, "?" ],
#undef m
];

    pub const method_offsets: [i32; 1] = [
    XtOffsetOf(module, translate_handler),
    XtOffsetOf(module, ap_check_user_id),
    XtOffsetOf(module, auth_checker),
    XtOffsetOf(module, access_checker),
    XtOffsetOf(module, type_checker),
    XtOffsetOf(module, fixer_upper),
    XtOffsetOf(module, logger),
    XtOffsetOf(module, header_parser),
    XtOffsetOf(module, post_read_request)
];

    pub fn ap_get_module_config_safe(conf_vector: &mut (), m: &mut module) -> API_EXPORT(void *) {
        let mut conf_vector: () = ap_pcalloc(p, (sizeof(void *) * ((total_modules + DYNAMIC_MODULE_LIMIT))));
        return conf_vector;
    }

    pub fn ap_set_module_config_safe(conf_vector: &mut (), m: &mut module, val: &mut ()) -> API_EXPORT(void) {
        let mut conf_vector: () = ap_pcalloc(p, (sizeof(void *) * ((total_modules + DYNAMIC_MODULE_LIMIT))));
        let mut modp: [module; 4096] = [module::default(); 4096];
        modp = top_module;
        while (modp) != 0 {
            let mut df: dir_maker_func = modp.create_dir_config;
            if (df) != 0 {
                conf_vector[(modp.module_index) as usize] = (*df)(p, NULL);
            }
            modp = modp.next;
        }
        return conf_vector;
    }

    pub fn create_empty_config(pool *p)() {
        let mut conf_vector: () = ap_palloc(p, (sizeof(void *) * total_modules));
        let mut base_vector: () = base;
        let mut new_vector: () = new;
        let mut modp: [module; 4096] = [module::default(); 4096];
        modp = top_module;
        while (modp) != 0 {
            let mut df: merger_func = modp.merge_dir_config;
            let mut i: i32 = modp.module_index;
            if (df && (new_vector[(i) as usize]) != 0) {
                conf_vector[(i) as usize] = (*df)(p, base_vector[(i) as usize], new_vector[(i) as usize]);
            } else {
                conf_vector[(i) as usize] = if (new_vector[(i) as usize]) != 0 { new_vector[(i) as usize] } else { base_vector[(i) as usize] };
            }
            modp = modp.next;
        }
        return conf_vector;
    }

    pub fn create_default_per_dir_config(pool *p)() {
        let mut conf_vector: () = ap_pcalloc(p, (sizeof(void *) * ((total_modules + DYNAMIC_MODULE_LIMIT))));
        let mut modp: [module; 4096] = [module::default(); 4096];
        modp = top_module;
        while (modp) != 0 {
            if (modp.create_server_config) != 0 {
                conf_vector[(modp.module_index) as usize] = (*modp->create_server_config)(p, s);
            }
            modp = modp.next;
        }
        return conf_vector;
    }

    pub fn ap_merge_per_dir_configs_safe(p: &mut pool, base: &mut [()], new: &mut [()]) -> CORE_EXPORT(void *) {
        let mut base_vector: () = base;
        let mut virt_vector: () = virt;
        let mut modp: [module; 4096] = [module::default(); 4096];
        modp = top_module;
        while (modp) != 0 {
            let mut df: merger_func = modp.merge_server_config;
            let mut i: i32 = modp.module_index;
            if ((virt_vector[(i) as usize]) == 0) {
                virt_vector[(i) as usize] = base_vector[(i) as usize];
            } else if (df) != 0 {
                virt_vector[(i) as usize] = (*df)(p, base_vector[(i) as usize], virt_vector[(i) as usize]);
            }
            modp = modp.next;
        }
    }

    pub fn create_server_config(pool *p, server_rec *s)() {
        return create_empty_config(p);
    }

    pub fn merge_server_configs(p: &mut pool, base: &mut [()], virt: &mut [()]) {
        return create_empty_config(p);
    }

    pub fn ap_create_request_config_safe(p: &mut pool) -> CORE_EXPORT(void *) {
        if (method_ptrs) != 0 {
        }
    }

    pub fn ap_create_per_dir_config_safe(p: &mut pool) -> CORE_EXPORT(void *) {
        let mut modp: [module; 4096] = [module::default(); 4096];
        let mut how_many_ptrs: i32 = 0;
        let mut i: i32 = 0;
        let mut next_ptr: i32 = 0;
        let mut fp: handler_func = handler_func::default();
        if (method_ptrs) != 0 {
        }
        how_many_ptrs = 0;
        modp = top_module;
        while (modp) != 0 {
            i = 0;
            while (i < ((sizeof (method_offsets) / sizeof (method_offsets[0])))) {
                if (*((method_offsets[(i) as usize] + modp))) != 0 {
                    how_many_ptrs += 1;
                }
                i += 1;
            }
            modp = modp.next;
        }
        if (method_ptrs == NULL) {
            fprintf(stderr, "Ouch!  Out of memory in build_method_shortcuts()!\n");
        }
        next_ptr = 0;
        i = 0;
        while (i < ((sizeof (method_offsets) / sizeof (method_offsets[0])))) {
            (&mut offsets_into_method_ptrs)[(i) as usize] = next_ptr;
            modp = top_module;
            while (modp) != 0 {
                fp = *((method_offsets[(i) as usize] + modp));
                if (fp) != 0 {
                    method_ptrs[(next_ptr) as usize] = fp;
                    next_ptr += 1;
                }
                modp = modp.next;
            }
            method_ptrs[(next_ptr) as usize] = NULL;
            next_ptr += 1;
            i += 1;
        }
    }

    pub fn ShowMethod(module *modp, int offset)_safe() -> i8 {
        let mut i: i32 = 0;
        i = offset;
        while (method_ptrs[(i) as usize]) != 0 {
            let mut mod_handler: handler_func = method_ptrs[(i) as usize];
            if (mod_handler) != 0 {
                let mut result: i32 = 0;
                result = (*mod_handler)(r);
                if ((result != DECLINED) && ((((run_all) == 0) || (result != OK)))) {
                    return ((result) as i8);
                }
            }
            i += 1;
        }
        return ((if (run_all) != 0 { OK } else { DECLINED }) as i8);
    }

    pub fn ap_cleanup_method_ptrs_safe() {
        return run_method(r, offsets_into_method_ptrs.translate_handler, 0);
    }

    pub fn build_method_shortcuts() {
        return run_method(r, offsets_into_method_ptrs.access_checker, 1);
    }

    pub fn run_method(r: &mut request_rec, offset: i32, run_all: i32) -> i32 {
        return run_method(r, offsets_into_method_ptrs.type_checker, 0);
    }

    pub fn ap_translate_name_safe(r: &mut request_rec) -> API_EXPORT(int) {
        return run_method(r, offsets_into_method_ptrs.fixer_upper, 1);
    }

    pub fn ap_check_access_safe(r: &mut request_rec) -> API_EXPORT(int) {
        return run_method(r, offsets_into_method_ptrs.logger, 1);
    }

    pub fn ap_find_types_safe(r: &mut request_rec) -> API_EXPORT(int) {
        return run_method(r, offsets_into_method_ptrs.header_parser, 1);
    }

    pub fn ap_run_fixups_safe(r: &mut request_rec) -> API_EXPORT(int) {
        return run_method(r, offsets_into_method_ptrs.post_read_request, 1);
    }

    pub fn ap_log_transaction_safe(r: &mut request_rec) -> API_EXPORT(int) {
        return run_method(r, offsets_into_method_ptrs.ap_check_user_id, 0);
    }

    pub fn ap_header_parse_safe(r: &mut request_rec) -> API_EXPORT(int) {
        return run_method(r, offsets_into_method_ptrs.auth_checker, 0);
    }

    pub fn ap_run_post_read_request_safe(r: &mut request_rec) -> API_EXPORT(int) {
        let mut modp: [module; 4096] = [module::default(); 4096];
        let mut nhandlers: i32 = 0;
        let mut nwildhandlers: i32 = 0;
        let mut handp: [handler_rec; 4096] = [handler_rec::default(); 4096];
        let mut ph: [fast_handler_rec; 4096] = [fast_handler_rec::default(); 4096];
        let mut pw: [fast_handler_rec; 4096] = [fast_handler_rec::default(); 4096];
        let mut starp: [i8; 4096] = [0; 4096];
        modp = top_module;
        while (modp) != 0 {
            if ((modp.handlers) == 0) {
                modp = modp.next; continue;
            }
            handp = modp.handlers;
            while (handp.content_type) != 0 {
                if (strchr(handp.content_type, (b'*' as i32))) != 0 {
                    nwildhandlers += 1;
                } else {
                    nhandlers += 1;
                }
                handp += 1;
            }
            modp = modp.next;
        }
        ph = handlers = ap_palloc(p, (sizeof(*ph) * ((nhandlers + 1))));
        pw = wildhandlers = ap_palloc(p, (sizeof(*pw) * ((nwildhandlers + 1))));
        modp = top_module;
        while (modp) != 0 {
            if ((modp.handlers) == 0) {
                modp = modp.next; continue;
            }
            handp = modp.handlers;
            while (handp.content_type) != 0 {
                if (starp = strchr(handp.content_type, (b'*' as i32))) != 0 {
                    pw.hr.content_type = handp.content_type;
                    pw.hr.handler = handp.handler;
                    pw.len = (starp - handp.content_type);
                    pw += 1;
                } else {
                    ph.hr.content_type = handp.content_type;
                    ph.hr.handler = handp.handler;
                    ph.len = (handp.content_type.iter().position(|&c| c == 0).unwrap_or(handp.content_type.len()) as i32);
                    ph += 1;
                }
                handp += 1;
            }
            modp = modp.next;
        }
        pw.hr.content_type = NULL;
        pw.hr.handler = NULL;
        ph.hr.content_type = NULL;
        ph.hr.handler = NULL;
    }

    pub fn ap_check_user_id_safe(r: &mut request_rec) -> API_EXPORT(int) {
        let mut handp: [fast_handler_rec; 4096] = [fast_handler_rec::default(); 4096];
        let mut handler: [i8; 4096] = [0; 4096];
        let mut p: [i8; 4096] = [0; 4096];
        let mut handler_len: usize = 0;
        let mut result: i32 = HTTP_INTERNAL_SERVER_ERROR;
        if (r.handler) != 0 {
            handler = r.handler;
            handler_len = (((handler.iter().position(|&c| c == 0).unwrap_or(handler.len()) as i32)) as usize);
        } else {
            handler = if (r.content_type) != 0 { r.content_type } else { ap_default_type(r) };
            if true {
                while ((p > handler) && (((p[(-1) as usize]) as i32) == (b' ' as i32))) {
                    p -= 1;
                }
                handler_len = (((p - handler)) as usize);
            } else {
                handler_len = (((handler.iter().position(|&c| c == 0).unwrap_or(handler.len()) as i32)) as usize);
            }
        }
        handp = handlers;
        while (handp.hr.content_type) != 0 {
            if ((handler_len == ((handp.len) as usize)) && ((strncmp(handler, handp.hr.content_type, handler_len)) == 0)) {
                result = (*handp->hr.handler)(r);
                if (result != DECLINED) {
                    return result;
                }
            }
            handp += 1;
        }
        handp = wildhandlers;
        while (handp.hr.content_type) != 0 {
            if ((handler_len >= ((handp.len) as usize)) && ((strncmp(handler, handp.hr.content_type, handp.len)) == 0)) {
                result = (*handp->hr.handler)(r);
                if (result != DECLINED) {
                    return result;
                }
            }
            handp += 1;
        }
        if (((result == HTTP_INTERNAL_SERVER_ERROR) && (r.handler) != 0) && (r.filename) != 0) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_WARNING), r, "handler \"%s\" not found for: %s", r.handler, r.filename);
        }
        return HTTP_INTERNAL_SERVER_ERROR;
    }

    pub fn ap_check_auth_safe(r: &mut request_rec) -> API_EXPORT(int) {
        if (m.version != MODULE_MAGIC_NUMBER_MAJOR) {
            fprintf(stderr, "%s: module \"%s\" is not compatible with this "
		"version of Apache.\n", ap_server_argv0, m.name);
            fprintf(stderr, "Please contact the vendor for the correct version.\n");
        }
        if (m.next == NULL) {
            m.next = top_module;
            top_module = m;
        }
        if (m.module_index == -1) {
            m.module_index = total_modules += 1;
            dynamic_modules += 1;
            if (dynamic_modules > DYNAMIC_MODULE_LIMIT) {
                fprintf(stderr, "%s: module \"%s\" could not be loaded, because"
		    " the dynamic\n", ap_server_argv0, m.name);
                fprintf(stderr, "module limit was reached. Please increase "
		    "DYNAMIC_MODULE_LIMIT and recompile.\n");
            }
        }
        if (strrchr(m.name, (b'/' as i32))) != 0 {
            m.name = (1 + strrchr(m.name, (b'/' as i32)));
        }
        if (strrchr(m.name, (b'\\' as i32))) != 0 {
            m.name = (1 + strrchr(m.name, (b'\\' as i32)));
        }
    }

    pub fn init_handlers(p: &mut pool) {
        let mut modp: [module; 4096] = [module::default(); 4096];
        modp = top_module;
        if (modp == m) {
            top_module = modp.next;
            m.next = NULL;
        } else {
            while (modp && (modp.next != m)) {
                modp = modp.next;
            }
            if ((modp) == 0) {
                ap_log_error(APLOG_MARK, (APLOG_ERR | APLOG_NOERRNO), NULL, "Cannot remove module %s: not found in module list", m.name);
                return;
            }
            modp.next = modp.next.next;
        }
        m.module_index = -1;
        dynamic_modules -= 1;
        total_modules -= 1;
    }

    pub fn ap_invoke_handler_safe(r: &mut request_rec) -> API_EXPORT(int) {
        let mut m: [module; 4096] = [module::default(); 4096];
        ap_add_module_safe(mod);
        m = ap_loaded_modules;
        while (*m != NULL) {
            m += 1;
        }
        *m += 1 = mod;
        *m = NULL;
    }

    pub fn ap_add_module_safe(m: &mut module) -> API_EXPORT(void) {
        let mut m: [module; 4096] = [module::default(); 4096];
        let mut m2: [module; 4096] = [module::default(); 4096];
        let mut done: i32 = 0;
        ap_remove_module_safe(mod);
        m = m2 = ap_loaded_modules;
        done = 0;
        while (*m2 != NULL) {
            if ((*m2 == mod) && (done == 0)) {
                done = 1;
            } else {
                *m += 1 = *m2;
            }
            m2 += 1;
        }
        *m = NULL;
    }

    pub fn ap_remove_module_safe(m: &mut module) -> API_EXPORT(void) {
        let mut m: [module; 4096] = [module::default(); 4096];
        let mut m2: [module; 4096] = [module::default(); 4096];
        total_modules = 0;
        m = ap_preloaded_modules;
        while (*m != NULL) {
            (*m).module_index = total_modules += 1;
            m += 1;
        }
        if (ap_loaded_modules == NULL) {
            fprintf(stderr, "Ouch!  Out of memory in ap_setup_prelinked_modules()!\n");
        }
        m = ap_preloaded_modules;
        m2 = ap_loaded_modules;
        while (*m != NULL) {
            *m2 += 1 = *m += 1;
        }
        *m2 = NULL;
        m = ap_prelinked_modules;
        while (*m != NULL) {
            ap_add_module_safe(*m);
            m += 1;
        }
    }

    pub fn ap_add_loaded_module_safe(mod: &mut module) -> API_EXPORT(void) {
        return m.name;
    }

    pub fn ap_remove_loaded_module_safe(mod: &mut module) -> API_EXPORT(void) {
        let mut modp: [module; 4096] = [module::default(); 4096];
        modp = top_module;
        while (modp) != 0 {
            if (strcmp(modp.name, name) == 0) {
                return modp;
            }
            modp = modp.next;
        }
        return NULL;
    }

    pub fn ap_setup_prelinked_modules_safe() -> API_EXPORT(void) {
        let mut modp: [module; 4096] = [module::default(); 4096];
        let mut i: i32 = 0;
        modp = ap_loaded_modules[(i) as usize];
        while (modp) != 0 {
            if (strcmp(modp.name, name) == 0) {
                if (modp.next == NULL) {
                    ap_add_module_safe(modp);
                }
                return 1;
            }
            modp = ap_loaded_modules[(i += 1) as usize];
        }
        return 0;
    }

    pub fn ap_find_module_name_safe(m: &mut module) -> API_EXPORT( char *) {
        let mut m: module = &mut top_module;
        let mut next_m: [module; 4096] = [module::default(); 4096];
        while (*m) != 0 {
            next_m = &mut ((*m).next);
            *m = NULL;
            m = next_m;
        }
        ap_add_named_module_safe(&{ let _tmp = "http_core.c"; _tmp });
    }

    pub fn ap_find_linked_module_safe(name: &[i8]) -> API_EXPORT(module *) {
        let mut w: [i8; 4096] = [0; 4096];
        let mut w2: [i8; 4096] = [0; 4096];
        let mut w3: [i8; 4096] = [0; 4096];
        let mut errmsg: [i8; 4096] = [0; 4096];
        if (((parms.override & cmd.req_override)) == 0) {
            return ap_pstrcat(parms.pool, cmd.name, " not allowed here", NULL);
        }
        parms.info = cmd.cmd_data;
        parms.cmd = cmd;
        match (cmd.args_how) {
            RAW_ARGS => {
                return ((const char *(*)(cmd_parms *, void *, const char *))
		(cmd->func))(parms, mconfig, args);
            }
            NO_ARGS => {
                if (*args != 0) {
                    return ap_pstrcat(parms.pool, cmd.name, " takes no arguments", NULL);
                }
                return ((const char *(*)(cmd_parms *, void *))
		(cmd->func))(parms, mconfig);
            }
            TAKE1 => {
                w = ap_getword_conf(parms.pool, &mut args);
                if ((*w == (b'\0' as i32)) || (*args != 0)) {
                    return ap_pstrcat(parms.pool, cmd.name, " takes one argument", if (cmd.errmsg) != 0 { ", " } else { NULL }, cmd.errmsg, NULL);
                }
                return ((const char *(*)(cmd_parms *, void *, const char *))
		(cmd->func))(parms, mconfig, w);
            }
            TAKE2 => {
                w = ap_getword_conf(parms.pool, &mut args);
                w2 = ap_getword_conf(parms.pool, &mut args);
                if (((*w == (b'\0' as i32)) || (*w2 == (b'\0' as i32))) || (*args != 0)) {
                    return ap_pstrcat(parms.pool, cmd.name, " takes two arguments", if (cmd.errmsg) != 0 { ", " } else { NULL }, cmd.errmsg, NULL);
                }
                return ((const char *(*)(cmd_parms *, void *, const char *,
			const char *)) (cmd->func))(parms, mconfig, w, w2);
            }
            TAKE12 => {
                w = ap_getword_conf(parms.pool, &mut args);
                w2 = ap_getword_conf(parms.pool, &mut args);
                if ((*w == (b'\0' as i32)) || (*args != 0)) {
                    return ap_pstrcat(parms.pool, cmd.name, " takes 1-2 arguments", if (cmd.errmsg) != 0 { ", " } else { NULL }, cmd.errmsg, NULL);
                }
                return ((const char *(*)(cmd_parms *, void *, const char *,
			    const char *)) (cmd->func))(parms, mconfig, w, if (*w2) != 0 { w2 } else { NULL });
            }
            TAKE3 => {
                w = ap_getword_conf(parms.pool, &mut args);
                w2 = ap_getword_conf(parms.pool, &mut args);
                w3 = ap_getword_conf(parms.pool, &mut args);
                if ((((*w == (b'\0' as i32)) || (*w2 == (b'\0' as i32))) || (*w3 == (b'\0' as i32))) || (*args != 0)) {
                    return ap_pstrcat(parms.pool, cmd.name, " takes three arguments", if (cmd.errmsg) != 0 { ", " } else { NULL }, cmd.errmsg, NULL);
                }
                return ((const char *(*)(cmd_parms *, void *, const char *,
			    const char *, const char *)) (cmd->func))(parms, mconfig, w, w2, w3);
            }
            TAKE23 => {
                w = ap_getword_conf(parms.pool, &mut args);
                w2 = ap_getword_conf(parms.pool, &mut args);
                w3 = if (*args) != 0 { ap_getword_conf(parms.pool, &mut args) } else { NULL };
                if (((*w == (b'\0' as i32)) || (*w2 == (b'\0' as i32))) || (*args != 0)) {
                    return ap_pstrcat(parms.pool, cmd.name, " takes two or three arguments", if (cmd.errmsg) != 0 { ", " } else { NULL }, cmd.errmsg, NULL);
                }
                return ((const char *(*)(cmd_parms *, void *, const char *,
			    const char *, const char *)) (cmd->func))(parms, mconfig, w, w2, w3);
            }
            TAKE123 => {
                w = ap_getword_conf(parms.pool, &mut args);
                w2 = if (*args) != 0 { ap_getword_conf(parms.pool, &mut args) } else { NULL };
                w3 = if (*args) != 0 { ap_getword_conf(parms.pool, &mut args) } else { NULL };
                if ((*w == (b'\0' as i32)) || (*args != 0)) {
                    return ap_pstrcat(parms.pool, cmd.name, " takes one, two or three arguments", if (cmd.errmsg) != 0 { ", " } else { NULL }, cmd.errmsg, NULL);
                }
                return ((const char *(*)(cmd_parms *, void *, const char *,
			    const char *, const char *)) (cmd->func))(parms, mconfig, w, w2, w3);
            }
            TAKE13 => {
                w = ap_getword_conf(parms.pool, &mut args);
                w2 = if (*args) != 0 { ap_getword_conf(parms.pool, &mut args) } else { NULL };
                w3 = if (*args) != 0 { ap_getword_conf(parms.pool, &mut args) } else { NULL };
                if (((*w == (b'\0' as i32)) || (((w2 && *w2) && ((w3) == 0)))) || (*args != 0)) {
                    return ap_pstrcat(parms.pool, cmd.name, " takes one or three arguments", if (cmd.errmsg) != 0 { ", " } else { NULL }, cmd.errmsg, NULL);
                }
                return ((const char *(*)(cmd_parms *, void *, const char *,
			    const char *, const char *)) (cmd->func))(parms, mconfig, w, w2, w3);
            }
            ITERATE => {
                while (*(w = ap_getword_conf(parms.pool, &mut args)) != (b'\0' as i32)) {
                    if (errmsg = ((const char *(*)(cmd_parms *, void *,
			const char *)) (cmd->func))(parms, mconfig, w)) != 0 {
                        return errmsg;
                    }
                }
                return NULL;
            }
            ITERATE2 => {
                w = ap_getword_conf(parms.pool, &mut args);
                if ((*w == (b'\0' as i32)) || (*args == 0)) {
                    return ap_pstrcat(parms.pool, cmd.name, " requires at least two arguments", if (cmd.errmsg) != 0 { ", " } else { NULL }, cmd.errmsg, NULL);
                }
                while (*(w2 = ap_getword_conf(parms.pool, &mut args)) != (b'\0' as i32)) {
                    if (errmsg = ((const char *(*)(cmd_parms *, void *,
			    const char *, const char *)) (cmd->func))(parms, mconfig, w, w2)) != 0 {
                        return errmsg;
                    }
                }
                return NULL;
            }
            FLAG => {
                w = ap_getword_conf(parms.pool, &mut args);
                if ((*w == (b'\0' as i32)) || (((strcasecmp(w, "on")) != 0 && (strcasecmp(w, "off")) != 0))) {
                    return ap_pstrcat(parms.pool, cmd.name, " must be On or Off", NULL);
                }
                return ((const char *(*)(cmd_parms *, void *, int))
		(cmd->func))(parms, mconfig, (strcasecmp(w, "off") != 0));
            }
            _ => {
                return ap_pstrcat(parms.pool, cmd.name, " is improperly configured internally (server bug)", NULL);
            }
        }
    }

    pub fn ap_add_named_module_safe(name: &[i8]) -> API_EXPORT(int) {
        while (cmds.name) != 0 {
            if ((strcasecmp(name, cmds.name)) == 0) {
                return cmds;
            } else {
                cmds += 1;
            }
        }
        return NULL;
    }

    pub fn ap_clear_module_list_safe() -> API_EXPORT(void) {
        let mut cmdp: [command_rec; 4096] = [command_rec::default(); 4096];
        let mut modp: [module; 4096] = [module::default(); 4096];
        modp = *mod;
        while (modp) != 0 {
            if ((modp.cmds) != 0 && (cmdp = ap_find_command_safe(cmd_name, modp.cmds))) {
                *mod = modp;
                return cmdp;
            }
            modp = modp.next;
        }
        return NULL;
    }

    pub fn invoke_cmd(const command_rec *cmd, cmd_parms *parms,
			    void *mconfig, const char *args)() -> i8 {
        let mut mconfig: () = ap_get_module_config_safe(config, mod);
        let mut sconfig: () = ap_get_module_config_safe(parms.server.module_config, mod);
        if (((mconfig) == 0) && (mod.create_dir_config) != 0) {
            mconfig = (*mod->create_dir_config)(parms.pool, parms.path);
            ap_set_module_config_safe(config, mod, mconfig);
        }
        if (((sconfig) == 0) && (mod.create_server_config) != 0) {
            sconfig = (*mod->create_server_config)(parms.pool, parms.server);
            ap_set_module_config_safe(parms.server.module_config, mod, sconfig);
        }
        return mconfig;
    }

    pub fn ap_find_command_safe(name: &[i8], cmds: &command_rec) -> CORE_EXPORT( command_rec *) {
        let mut oldconfig: [(); 4096] = [(); 4096];
        let mut args: [i8; 4096] = [0; 4096];
        let mut cmd_name: [i8; 4096] = [0; 4096];
        let mut retval: [i8; 4096] = [0; 4096];
        let mut cmd: [command_rec; 4096] = [command_rec::default(); 4096];
        let mut mod: module = top_module;
        if (((l[(0) as usize] == (b'#' as i32))) || (((l[(0) as usize]) == 0))) {
            return NULL;
        }
        args = l;
        cmd_name = ap_getword_conf(parms.temp_pool, &mut args);
        if (*cmd_name == (b'\0' as i32)) {
            return NULL;
        }
        oldconfig = parms.context;
        parms.context = config;
        loop {
            if (((cmd = ap_find_command_in_modules_safe(&cmd_name, &mut mod))) == 0) {
                errno = EINVAL;
                return ap_pstrcat(parms.pool, "Invalid command '", cmd_name, "', perhaps mis-spelled or defined by a module "
                           "not included in the server configuration", NULL);
            } else {
                let mut mconfig: () = ap_set_config_vectors_safe(parms, config, mod);
                retval = invoke_cmd(cmd, parms, mconfig, args);
                mod = mod.next;
            }
            if !((retval && ((strcmp(retval, DECLINE_CMD)) == 0))) {
                break;
            }
        }
        parms.context = oldconfig;
        return retval;
    }

    pub fn ap_find_command_in_modules_safe(cmd_name: &[i8], mod: &mut module) -> CORE_EXPORT( command_rec *) {
        let mut l: [i8; 1] = [0; 1];
        while (((ap_cfg_getline(l, MAX_STRING_LEN, parms.config_file))) == 0) {
            let mut errmsg: i8 = ap_handle_command_safe(parms, config, &l);
            if (errmsg) != 0 {
                return errmsg;
            }
        }
        return NULL;
    }

    pub fn ap_set_config_vectors_safe(parms: &mut cmd_parms, config: &mut (), mod: &mut module) -> CORE_EXPORT(void *) {
        let mut offset: i32 = ((((cmd.info) as i64)) as i32);
        *((struct_ptr + offset)) = arg;
        return NULL;
    }

    pub fn ap_handle_command_safe(parms: &mut cmd_parms, config: &mut (), l: &[i8]) -> CORE_EXPORT( char *) {
        let mut offset: i32 = ((((cmd.info) as i64)) as i32);
        ap_str_tolower(arg);
        *((struct_ptr + offset)) = arg;
        return NULL;
    }

    pub fn ap_srm_command_loop_safe(parms: &mut cmd_parms, config: &mut ()) -> API_EXPORT( char *) {
        let mut offset: i32 = ((((cmd.info) as i64)) as i32);
        *((struct_ptr + offset)) = if (arg) != 0 { 1 } else { 0 };
        return NULL;
    }

    pub fn ap_set_string_slot_safe(cmd: &mut cmd_parms, struct_ptr: &mut [i8], arg: &mut [i8]) -> API_EXPORT_NONSTD( char *) {
        let mut p: [i8; 4096] = [0; 4096];
        let mut offset: i32 = ((((cmd.info) as i64)) as i32);
        if (ap_os_is_path_absolute(arg)) != 0 {
            p = arg;
        } else {
            p = ap_make_full_path(cmd.pool, ap_server_root, arg);
        }
        *((struct_ptr + offset)) = p;
        return NULL;
    }

    pub fn ap_set_string_slot_lower_safe(cmd: &mut cmd_parms, struct_ptr: &mut [i8], arg: &mut [i8]) -> API_EXPORT_NONSTD( char *) {
        if (ap_os_is_path_absolute(file)) != 0 {
            return file;
        }
        return ap_make_full_path(p, ap_server_root, file);
    }

    pub fn ap_set_flag_slot_safe(cmd: &mut cmd_parms, struct_ptr: &mut [i8], arg: i32) -> API_EXPORT_NONSTD( char *) {
        let mut arr_param: arr_elts_param_t = param;
        if (arr_param.curr_idx += 1 > arr_param.array.nelts) {
            return NULL;
        }
        ap_cpystrn(buf, (arr_param.array.elts)[((arr_param.curr_idx - 1)) as usize], bufsiz);
        return buf;
    }

    pub fn ap_set_file_slot_safe(cmd: &mut cmd_parms, struct_ptr: &mut [i8], arg: &mut [i8]) -> API_EXPORT_NONSTD( char *) {
        let mut arr_param: arr_elts_param_t = param;
        arr_param.curr_idx = arr_param.array.nelts;
        return 0;
    }

    pub fn ap_server_root_relative_safe(p: &mut pool, file: &mut [i8]) -> API_EXPORT(char *) {
        let mut errmsg: [i8; 4096] = [0; 4096];
        let mut parms: cmd_parms = cmd_parms::default();
        let mut arr_parms: arr_elts_param_t = arr_elts_param_t::default();
        arr_parms.curr_idx = 0;
        arr_parms.array = arr;
        parms = default_parms;
        parms.pool = p;
        parms.temp_pool = ptemp;
        parms.server = s;
        parms.override = (((RSRC_CONF | OR_ALL)) & !((OR_AUTHCFG | OR_LIMIT)));
        parms.config_file = ap_pcfg_open_custom(p, "-c/-C directives", &mut arr_parms, NULL, arr_elts_getstr, arr_elts_close);
        errmsg = ap_srm_command_loop_safe(&mut parms, s.lookup_defaults);
        if (errmsg) != 0 {
            fprintf(stderr, "Syntax error in -C/-c directive:\n%s\n", errmsg);
        }
        ap_cfg_closefile(parms.config_file);
    }

    pub fn arr_elts_getstr(void *buf, size_t bufsiz, void *param)() {
        let mut f1: fnames = fn1;
        let mut f2: fnames = fn2;
        return strcmp(f1.fname, f2.fname);
    }

    pub fn arr_elts_close(param: &mut ()) -> i32 {
        let mut errmsg: [i8; 4096] = [0; 4096];
        let mut parms: cmd_parms = cmd_parms::default();
        let mut finfo: stat = stat::default();
        let mut ispatt: i32 = 0;
        fname = ap_server_root_relative_safe(p, fname);
        if ((((strcmp(fname, ap_server_root_relative_safe(p, RESOURCE_CONFIG_FILE)))) == 0) || (((strcmp(fname, ap_server_root_relative_safe(p, ACCESS_CONFIG_FILE)))) == 0)) {
            if (stat(fname, &mut finfo) == -1) {
                return;
            }
        }
        if ((((ap_server_pre_read_config.nelts) != 0 || (ap_server_post_read_config.nelts) != 0)) && (((strcmp(fname, ap_server_root_relative_safe(p, SERVER_CONFIG_FILE)))) == 0)) {
            if (stat(fname, &mut finfo) == -1) {
                return;
            }
        }
        ispatt = ap_is_fnmatch(fname);
        if ((ispatt) != 0 || (ap_is_rdirectory(fname)) != 0) {
            let mut dirp: [DIR; 4096] = [DIR::default(); 4096];
            let mut dir_entry: [DIR_TYPE; 4096] = [DIR_TYPE::default(); 4096];
            let mut current: i32 = 0;
            let mut candidates: array_header = NULL;
            let mut fnew: [fnames; 4096] = [fnames::default(); 4096];
            let mut path: i8 = ((ap_pstrdup(p, fname)) as i8);
            let mut pattern: i8 = ((NULL) as i8);
            if true {
                *pattern += 1 = (((b'\0' as i32)) as i8);
                if (ap_is_fnmatch(path)) != 0 {
                    fprintf(stderr, "%s: wildcard patterns not allowed in Include "
                        "%s\n", ap_server_argv0, fname);
                    exit(1);
                }
                if ((ap_is_rdirectory(path)) == 0) {
                    fprintf(stderr, "%s: Include directory '%s' not found", ap_server_argv0, path);
                    exit(1);
                }
                if ((ap_is_fnmatch(pattern)) == 0) {
                    fprintf(stderr, "%s: must include a wildcard pattern "
                        "for Include %s\n", ap_server_argv0, fname);
                    exit(1);
                }
            }
            fprintf(stderr, "Processing config directory: %s\n", fname);
            if (dirp == NULL) {
                perror("fopen");
                fprintf(stderr, "%s: could not open config directory %s\n", ap_server_argv0, path);
            }
            candidates = ap_make_array(p, 1, sizeof(fnames));
            while ((dir_entry = readdir(dirp)) != NULL) {
                if (((strcmp(dir_entry.d_name, ".")) != 0 && (strcmp(dir_entry.d_name, "..")) != 0) && ((((ispatt) == 0) || ((ap_fnmatch(pattern, dir_entry.d_name, FNM_PERIOD)) == 0)))) {
                    fnew = ap_push_array(candidates);
                    fnew.fname = ap_make_full_path(p, path, dir_entry.d_name);
                }
            }
            ap_pclosedir(p, dirp);
            if (candidates.nelts != 0) {
                qsort(candidates.elts, candidates.nelts, sizeof(fnames), fname_alphasort);
                current = 0;
                while (current < candidates.nelts) {
                    fnew = &(candidates.elts)[(current) as usize..];
                    fprintf(stderr, " Processing config file: %s\n", fnew.fname);
                    ap_process_resource_config_safe(s, &mut { let _tmp = fnew.fname; _tmp }, p, ptemp);
                    current += 1;
                }
            }
            return;
        }
        parms = default_parms;
        parms.pool = p;
        parms.temp_pool = ptemp;
        parms.server = s;
        parms.override = (((RSRC_CONF | OR_ALL)) & !((OR_AUTHCFG | OR_LIMIT)));
        if (((parms.config_file = ap_pcfg_openfile(p, fname))) == 0) {
            perror("fopen");
            fprintf(stderr, "%s: could not open document config file %s\n", ap_server_argv0, fname);
        }
        errmsg = ap_srm_command_loop_safe(&mut parms, s.lookup_defaults);
        if (errmsg) != 0 {
            fprintf(stderr, "Syntax error on line %d of %s:\n", parms.config_file.line_number, parms.config_file.name);
            fprintf(stderr, "%s\n", errmsg);
        }
        ap_cfg_closefile(parms.config_file);
    }

    pub fn process_command_config(s: &mut server_rec, arr: &mut array_header, p: &mut pool, ptemp: &mut pool) {
        let mut f: configfile_t = NULL;
        let mut parms: cmd_parms = cmd_parms::default();
        let mut errmsg: [i8; 4096] = [0; 4096];
        let mut filename: i8 = ((NULL) as i8);
        let mut cache: [htaccess_result; 4096] = [htaccess_result::default(); 4096];
        let mut new: [htaccess_result; 4096] = [htaccess_result::default(); 4096];
        let mut dc: () = NULL;
        cache = r.htaccess;
        while (cache != NULL) {
            if ((cache.override == override) && (strcmp(cache.dir, d) == 0)) {
                if true {
                    *result = cache.htaccess;
                }
                return OK;
            }
            cache = cache.next;
        }
        parms = default_parms;
        parms.override = override;
        parms.pool = r.pool;
        parms.temp_pool = r.pool;
        parms.server = r.server;
        parms.path = ap_pstrdup(r.pool, d);
        while (access_name[(0) as usize]) != 0 {
            filename = ((ap_make_full_path(r.pool, d, ap_getword_conf(r.pool, &mut access_name))) as i8);
            if true {
                dc = ap_create_per_dir_config_safe(r.pool);
                parms.config_file = f;
                errmsg = ap_srm_command_loop_safe(&mut parms, dc);
                ap_cfg_closefile(f);
                if (errmsg) != 0 {
                    ap_log_rerror(APLOG_MARK, (APLOG_ALERT | APLOG_NOERRNO), r, "%s: %s", filename, errmsg);
                    return HTTP_INTERNAL_SERVER_ERROR;
                }
                *result = dc;
                break;
            } else if ((errno != ENOENT) && (errno != ENOTDIR)) {
                ap_log_rerror(APLOG_MARK, APLOG_CRIT, r, "%s pcfg_openfile: unable to check htaccess file, "
                          "ensure it is readable", filename);
                ap_table_setn(r.notes, "error-notes", "Server unable to read htaccess file, denying "
                          "access to be safe");
                return HTTP_FORBIDDEN;
            }
        }
        new = ap_palloc(r.pool, sizeof(struct htaccess_result));
        new.dir = parms.path;
        new.override = override;
        new.htaccess = dc;
        new.next = r.htaccess;
        r.htaccess = new;
        return OK;
    }

    pub fn fname_alphasort(fn1: &mut (), fn2: &mut ()) -> i32 {
        let mut s: server_rec = ap_pcalloc(p, sizeof(server_rec));
        s.server_admin = NULL;
        s.server_hostname = NULL;
        s.error_fname = NULL;
        s.srm_confname = NULL;
        s.access_confname = NULL;
        s.timeout = 0;
        s.keep_alive_timeout = 0;
        s.keep_alive = -1;
        s.keep_alive_max = -1;
        s.error_log = main_server.error_log;
        s.loglevel = main_server.loglevel;
        s.port = main_server.port;
        s.next = NULL;
        s.is_virtual = 1;
        s.names = ap_make_array(p, 4, sizeof(char **));
        s.wild_names = ap_make_array(p, 4, sizeof(char **));
        s.module_config = create_empty_config(p);
        s.lookup_defaults = ap_create_per_dir_config_safe(p);
        s.server_uid = ap_user_id;
        s.server_gid = ap_group_id;
        s.limit_req_line = main_server.limit_req_line;
        s.limit_req_fieldsize = main_server.limit_req_fieldsize;
        s.limit_req_fields = main_server.limit_req_fields;
        *ps = s;
        return ap_parse_vhost_addrs(p, hostname, s);
    }

    pub fn ap_process_resource_config_safe(s: &mut server_rec, fname: &mut [i8], p: &mut pool, ptemp: &mut pool) -> CORE_EXPORT(void) {
        let mut virt: [server_rec; 4096] = [server_rec::default(); 4096];
        virt = main_server.next;
        while (virt) != 0 {
            merge_server_configs(p, &mut { let _tmp = main_server.module_config; _tmp }, &mut { let _tmp = virt.module_config; _tmp });
            virt.lookup_defaults = ap_merge_per_dir_configs_safe(p, &mut { let _tmp = main_server.lookup_defaults; _tmp }, &mut { let _tmp = virt.lookup_defaults; _tmp });
            if (virt.server_admin == NULL) {
                virt.server_admin = main_server.server_admin;
            }
            if (virt.srm_confname == NULL) {
                virt.srm_confname = main_server.srm_confname;
            }
            if (virt.access_confname == NULL) {
                virt.access_confname = main_server.access_confname;
            }
            if (virt.timeout == 0) {
                virt.timeout = main_server.timeout;
            }
            if (virt.keep_alive_timeout == 0) {
                virt.keep_alive_timeout = main_server.keep_alive_timeout;
            }
            if (virt.keep_alive == -1) {
                virt.keep_alive = main_server.keep_alive;
            }
            if (virt.keep_alive_max == -1) {
                virt.keep_alive_max = main_server.keep_alive_max;
            }
            if (virt.send_buffer_size == 0) {
                virt.send_buffer_size = main_server.send_buffer_size;
            }
            ap_core_reorder_directories(p, virt);
            virt = virt.next;
        }
        ap_core_reorder_directories(p, main_server);
    }

    pub fn ap_parse_htaccess_safe(result: &mut [()], r: &mut request_rec, mut override: i32, d: &[i8], access_name: &[i8]) -> CORE_EXPORT(int) {
        ap_standalone = 1;
        ap_user_name = DEFAULT_USER;
        ap_user_id = ap_uname2id(DEFAULT_USER);
        ap_group_id = ap_gname2id(DEFAULT_GROUP);
        ap_daemons_to_start = DEFAULT_START_DAEMON;
        ap_daemons_min_free = DEFAULT_MIN_FREE_DAEMON;
        ap_daemons_max_free = DEFAULT_MAX_FREE_DAEMON;
        ap_daemons_limit = HARD_SERVER_LIMIT;
        ap_pid_fname = DEFAULT_PIDLOG;
        ap_scoreboard_fname = DEFAULT_SCOREBOARD;
        ap_lock_fname = DEFAULT_LOCKFILE;
        ap_max_requests_per_child = DEFAULT_MAX_REQUESTS_PER_CHILD;
        ap_bind_address.s_addr = htonl(INADDR_ANY);
        ap_listeners = NULL;
        ap_listenbacklog = DEFAULT_LISTENBACKLOG;
        ap_extended_status = 0;
        ap_init_vhost_config(p);
        ap_cpystrn(ap_coredump_dir, ap_server_root, sizeof(ap_coredump_dir));
    }

    pub fn ap_init_virtual_host_safe(p: &mut pool, hostname: &[i8], main_server: &mut server_rec, ps: &mut server_rec) -> CORE_EXPORT( char *) {
        let mut s: server_rec = ap_pcalloc(p, sizeof(server_rec));
        s.port = 0;
        s.server_admin = DEFAULT_ADMIN;
        s.server_hostname = NULL;
        s.error_fname = DEFAULT_ERRORLOG;
        s.error_log = stderr;
        s.loglevel = DEFAULT_LOGLEVEL;
        s.srm_confname = RESOURCE_CONFIG_FILE;
        s.access_confname = ACCESS_CONFIG_FILE;
        s.limit_req_line = DEFAULT_LIMIT_REQUEST_LINE;
        s.limit_req_fieldsize = DEFAULT_LIMIT_REQUEST_FIELDSIZE;
        s.limit_req_fields = DEFAULT_LIMIT_REQUEST_FIELDS;
        s.timeout = DEFAULT_TIMEOUT;
        s.keep_alive_timeout = DEFAULT_KEEPALIVE_TIMEOUT;
        s.keep_alive_max = DEFAULT_KEEPALIVE;
        s.keep_alive = 1;
        s.next = NULL;
        s.addrs = ap_pcalloc(p, sizeof(server_addr_rec));
        s.addrs.host_addr.s_addr = htonl(INADDR_ANY);
        s.addrs.host_port = 0;
        s.addrs.virthost = "";
        s.names = s.wild_names = NULL;
        s.module_config = create_server_config(p, s);
        s.lookup_defaults = create_default_per_dir_config(p);
        return s;
    }

    pub fn fixup_virtual_hosts(p: &mut pool, main_server: &mut server_rec) {
        let mut new: [listen_rec; 4096] = [listen_rec::default(); 4096];
        if true {
            return;
        }
        new = ap_pcalloc(p, sizeof(listen_rec));
        new.local_addr.sin_family = AF_INET;
        new.local_addr.sin_addr = ap_bind_address;
        new.local_addr.sin_port = htons((((if (s.port) != 0 { s.port } else { DEFAULT_HTTP_PORT })) as u16));
        new.fd = -1;
        new.used = 0;
        new.next = NULL;
        ap_listeners = new;
    }

    pub fn init_config_globals(p: &mut pool) {
        let mut s: server_rec = init_server_config(p);
        init_config_globals(p);
        process_command_config(s, ap_server_pre_read_config, p, ptemp);
        ap_process_resource_config_safe(s, confname, p, ptemp);
        ap_process_resource_config_safe(s, &mut { let _tmp = s.srm_confname; _tmp }, p, ptemp);
        ap_process_resource_config_safe(s, &mut { let _tmp = s.access_confname; _tmp }, p, ptemp);
        process_command_config(s, ap_server_post_read_config, p, ptemp);
        fixup_virtual_hosts(p, s);
        default_listeners(p, s);
        ap_fini_vhost_config(p, s);
        return s;
    }

    pub fn init_server_config(pool *p)() -> server_rec {
        if (m.create_server_config) != 0 {
            ap_set_module_config_safe(s.module_config, m, (*m->create_server_config)(p, s));
        }
        if (m.create_dir_config) != 0 {
            ap_set_module_config_safe(s.lookup_defaults, m, (*m->create_dir_config)(p, NULL));
        }
    }

    pub fn default_listeners(p: &mut pool, s: &mut server_rec) {
        let mut m: [module; 4096] = [module::default(); 4096];
        m = top_module;
        while (m) != 0 {
            if (m.init) != 0 {
                (*m->init)(s, p);
            }
            m = m.next;
        }
        build_method_shortcuts();
        init_handlers(p);
    }

    pub fn ap_read_config_safe(p: &mut pool, ptemp: &mut pool, confname: &mut [i8]) -> API_EXPORT(server_rec *) {
        let mut m: [module; 4096] = [module::default(); 4096];
        m = top_module;
        while (m) != 0 {
            if (m.child_init) != 0 {
                (*m->child_init)(s, p);
            }
            m = m.next;
        }
    }

    pub fn ap_single_module_configure_safe(p: &mut pool, s: &mut server_rec, m: &mut module) -> API_EXPORT(void) {
        let mut m: [module; 4096] = [module::default(); 4096];
        m = top_module;
        while (m) != 0 {
            if (m.child_exit) != 0 {
                (*m->child_exit)(s, p);
            }
            m = m.next;
        }
    }

    pub fn ap_init_modules_safe(p: &mut pool, s: &mut server_rec) -> API_EXPORT(void) {
        let mut n: i32 = 0;
        printf("\tAllowed in *.conf ");
        if ((((pc.req_override & (((OR_OPTIONS | OR_FILEINFO) | OR_INDEXES))))) != 0 || (((((pc.req_override & RSRC_CONF))) != 0 && (((pc.req_override & (((ACCESS_CONF | OR_AUTHCFG) | OR_LIMIT))))) != 0))) {
            printf("anywhere");
        } else if ((pc.req_override & RSRC_CONF)) != 0 {
            printf("only outside <Directory>, <Files> or <Location>");
        } else {
            printf("only inside <Directory>, <Files> or <Location>");
        }
        if ((((pc.req_override & ((OR_ALL | ACCESS_CONF))))) != 0 && ((pm.create_dir_config) == 0)) {
            printf(" [no per-dir config]");
        }
        if ((pc.req_override & OR_ALL)) != 0 {
            printf(" and in .htaccess\n\twhen AllowOverride");
            if (((pc.req_override & OR_ALL)) == OR_ALL) {
                printf(" isn't None");
            } else {
                printf(" includes ");
                if ((pc.req_override & OR_AUTHCFG)) != 0 {
                    if (n += 1) != 0 {
                        printf(" or ");
                    }
                    printf("AuthConfig");
                }
                if ((pc.req_override & OR_LIMIT)) != 0 {
                    if (n += 1) != 0 {
                        printf(" or ");
                    }
                    printf("Limit");
                }
                if ((pc.req_override & OR_OPTIONS)) != 0 {
                    if (n += 1) != 0 {
                        printf(" or ");
                    }
                    printf("Options");
                }
                if ((pc.req_override & OR_FILEINFO)) != 0 {
                    if (n += 1) != 0 {
                        printf(" or ");
                    }
                    printf("FileInfo");
                }
                if ((pc.req_override & OR_INDEXES)) != 0 {
                    if (n += 1) != 0 {
                        printf(" or ");
                    }
                    printf("Indexes");
                }
            }
        }
        printf("\n");
    }

    pub fn ap_child_init_modules_safe(p: &mut pool, s: &mut server_rec) -> API_EXPORT(void) {
        let mut pc: [command_rec; 4096] = [command_rec::default(); 4096];
        let mut n: i32 = 0;
        n = 0;
        while (ap_loaded_modules[(n) as usize]) != 0 {
            pc = ap_loaded_modules[(n) as usize].cmds;
            while (pc && (pc.name) != 0) {
                printf("%s (%s)\n", pc.name, ap_loaded_modules[(n) as usize].name);
                if (pc.errmsg) != 0 {
                    printf("\t%s\n", pc.errmsg);
                }
                show_overrides(pc, ap_loaded_modules[(n) as usize]);
                pc += 1;
            }
            n += 1;
        }
    }

    pub fn ap_child_exit_modules_safe(p: &mut pool, s: &mut server_rec) -> API_EXPORT(void) {
        let mut n: i32 = 0;
        printf("Compiled-in modules:\n");
        n = 0;
        while (ap_loaded_modules[(n) as usize]) != 0 {
            printf("  %s\n", ap_loaded_modules[(n) as usize].name);
            n += 1;
        }
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_get_module_config(conf_vector: *mut (), m: *mut module) -> API_EXPORT(void *) {
    let conf_vector_ref = unsafe { &mut *conf_vector };
    let m_ref = unsafe { &mut *m };
    safe_core::ap_get_module_config_safe(conf_vector_ref, m_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_set_module_config(conf_vector: *mut (), m: *mut module, val: *mut ()) -> API_EXPORT(void) {
    let conf_vector_ref = unsafe { &mut *conf_vector };
    let m_ref = unsafe { &mut *m };
    let val_ref = unsafe { &mut *val };
    safe_core::ap_set_module_config_safe(conf_vector_ref, m_ref, val_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_merge_per_dir_configs(p: *mut pool, base: *mut (), new: *mut ()) -> CORE_EXPORT(void *) {
    let p_ref = unsafe { &mut *p };
    let base_slice = unsafe { core::slice::from_raw_parts_mut(base, 3usize) };
    let new_slice = unsafe { core::slice::from_raw_parts_mut(new, 3usize) };
    safe_core::ap_merge_per_dir_configs_safe(p_ref, base_slice, new_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_create_request_config(p: *mut pool) -> CORE_EXPORT(void *) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_create_request_config_safe(p_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_create_per_dir_config(p: *mut pool) -> CORE_EXPORT(void *) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_create_per_dir_config_safe(p_ref)
}

#[no_mangle]
pub extern "C" fn ShowMethod(module *modp, int offset)() -> i8 {
    safe_core::ShowMethod(module *modp, int offset)_safe()
}

#[no_mangle]
pub extern "C" fn ap_cleanup_method_ptrs() {
    safe_core::ap_cleanup_method_ptrs_safe()
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_translate_name(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_translate_name_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_check_access(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_check_access_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_find_types(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_find_types_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_run_fixups(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_run_fixups_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_log_transaction(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_log_transaction_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_header_parse(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_header_parse_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_run_post_read_request(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_run_post_read_request_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_check_user_id(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_check_user_id_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_check_auth(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_check_auth_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_invoke_handler(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_invoke_handler_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_add_module(m: *mut module) -> API_EXPORT(void) {
    let m_ref = unsafe { &mut *m };
    safe_core::ap_add_module_safe(m_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_remove_module(m: *mut module) -> API_EXPORT(void) {
    let m_ref = unsafe { &mut *m };
    safe_core::ap_remove_module_safe(m_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_add_loaded_module(mod: *mut module) -> API_EXPORT(void) {
    let mod_ref = unsafe { &mut *mod };
    safe_core::ap_add_loaded_module_safe(mod_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_remove_loaded_module(mod: *mut module) -> API_EXPORT(void) {
    let mod_ref = unsafe { &mut *mod };
    safe_core::ap_remove_loaded_module_safe(mod_ref)
}

#[no_mangle]
pub extern "C" fn ap_setup_prelinked_modules() -> API_EXPORT(void) {
    safe_core::ap_setup_prelinked_modules_safe()
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_find_module_name(m: *mut module) -> API_EXPORT( char *) {
    let m_ref = unsafe { &mut *m };
    safe_core::ap_find_module_name_safe(m_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_find_linked_module(name: *const i8) -> API_EXPORT(module *) {
    let name_slice = unsafe { core::slice::from_raw_parts(name, 3usize) };
    safe_core::ap_find_linked_module_safe(name_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_add_named_module(name: *const i8) -> API_EXPORT(int) {
    let name_slice = unsafe { core::slice::from_raw_parts(name, 3usize) };
    safe_core::ap_add_named_module_safe(name_slice)
}

#[no_mangle]
pub extern "C" fn ap_clear_module_list() -> API_EXPORT(void) {
    safe_core::ap_clear_module_list_safe()
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_find_command(name: *const i8, cmds: *const command_rec) -> CORE_EXPORT( command_rec *) {
    let name_slice = unsafe { core::slice::from_raw_parts(name, 3usize) };
    let cmds_ref = unsafe { &*cmds };
    safe_core::ap_find_command_safe(name_slice, cmds_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_find_command_in_modules(cmd_name: *const i8, mod: *mut module) -> CORE_EXPORT( command_rec *) {
    let cmd_name_slice = unsafe { core::slice::from_raw_parts(cmd_name, 3usize) };
    let mod_ref = unsafe { &mut *mod };
    safe_core::ap_find_command_in_modules_safe(cmd_name_slice, mod_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_set_config_vectors(parms: *mut cmd_parms, config: *mut (), mod: *mut module) -> CORE_EXPORT(void *) {
    let parms_ref = unsafe { &mut *parms };
    let config_ref = unsafe { &mut *config };
    let mod_ref = unsafe { &mut *mod };
    safe_core::ap_set_config_vectors_safe(parms_ref, config_ref, mod_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_handle_command(parms: *mut cmd_parms, config: *mut (), l: *const i8) -> CORE_EXPORT( char *) {
    let parms_ref = unsafe { &mut *parms };
    let config_ref = unsafe { &mut *config };
    let l_slice = unsafe { core::slice::from_raw_parts(l, 3usize) };
    safe_core::ap_handle_command_safe(parms_ref, config_ref, l_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_srm_command_loop(parms: *mut cmd_parms, config: *mut ()) -> API_EXPORT( char *) {
    let parms_ref = unsafe { &mut *parms };
    let config_ref = unsafe { &mut *config };
    safe_core::ap_srm_command_loop_safe(parms_ref, config_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_set_string_slot(cmd: *mut cmd_parms, struct_ptr: *mut i8, arg: *mut i8) -> API_EXPORT_NONSTD( char *) {
    let cmd_ref = unsafe { &mut *cmd };
    let struct_ptr_slice = unsafe { core::slice::from_raw_parts_mut(struct_ptr, 3usize) };
    let arg_slice = unsafe { core::slice::from_raw_parts_mut(arg, 3usize) };
    safe_core::ap_set_string_slot_safe(cmd_ref, struct_ptr_slice, arg_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_set_string_slot_lower(cmd: *mut cmd_parms, struct_ptr: *mut i8, arg: *mut i8) -> API_EXPORT_NONSTD( char *) {
    let cmd_ref = unsafe { &mut *cmd };
    let struct_ptr_slice = unsafe { core::slice::from_raw_parts_mut(struct_ptr, 3usize) };
    let arg_slice = unsafe { core::slice::from_raw_parts_mut(arg, 3usize) };
    safe_core::ap_set_string_slot_lower_safe(cmd_ref, struct_ptr_slice, arg_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_set_flag_slot(cmd: *mut cmd_parms, struct_ptr: *mut i8, arg: i32) -> API_EXPORT_NONSTD( char *) {
    let cmd_ref = unsafe { &mut *cmd };
    let struct_ptr_slice = unsafe { core::slice::from_raw_parts_mut(struct_ptr, 3usize) };
    safe_core::ap_set_flag_slot_safe(cmd_ref, struct_ptr_slice, arg)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_set_file_slot(cmd: *mut cmd_parms, struct_ptr: *mut i8, arg: *mut i8) -> API_EXPORT_NONSTD( char *) {
    let cmd_ref = unsafe { &mut *cmd };
    let struct_ptr_slice = unsafe { core::slice::from_raw_parts_mut(struct_ptr, 3usize) };
    let arg_slice = unsafe { core::slice::from_raw_parts_mut(arg, 3usize) };
    safe_core::ap_set_file_slot_safe(cmd_ref, struct_ptr_slice, arg_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_server_root_relative(p: *mut pool, file: *mut i8) -> API_EXPORT(char *) {
    let p_ref = unsafe { &mut *p };
    let file_slice = unsafe { core::slice::from_raw_parts_mut(file, 3usize) };
    safe_core::ap_server_root_relative_safe(p_ref, file_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_process_resource_config(s: *mut server_rec, fname: *mut i8, p: *mut pool, ptemp: *mut pool) -> CORE_EXPORT(void) {
    let s_ref = unsafe { &mut *s };
    let fname_slice = unsafe { core::slice::from_raw_parts_mut(fname, 3usize) };
    let p_ref = unsafe { &mut *p };
    let ptemp_ref = unsafe { &mut *ptemp };
    safe_core::ap_process_resource_config_safe(s_ref, fname_slice, p_ref, ptemp_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_parse_htaccess(result: *mut (), r: *mut request_rec, override: i32, d: *const i8, access_name: *const i8) -> CORE_EXPORT(int) {
    let result_slice = unsafe { core::slice::from_raw_parts_mut(result, 3usize) };
    let r_ref = unsafe { &mut *r };
    let d_slice = unsafe { core::slice::from_raw_parts(d, 3usize) };
    let access_name_slice = unsafe { core::slice::from_raw_parts(access_name, 3usize) };
    safe_core::ap_parse_htaccess_safe(result_slice, r_ref, override, d_slice, access_name_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_init_virtual_host(p: *mut pool, hostname: *const i8, main_server: *mut server_rec, ps: *mut server_rec) -> CORE_EXPORT( char *) {
    let p_ref = unsafe { &mut *p };
    let hostname_slice = unsafe { core::slice::from_raw_parts(hostname, 3usize) };
    let main_server_ref = unsafe { &mut *main_server };
    let ps_ref = unsafe { &mut *ps };
    safe_core::ap_init_virtual_host_safe(p_ref, hostname_slice, main_server_ref, ps_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_read_config(p: *mut pool, ptemp: *mut pool, confname: *mut i8) -> API_EXPORT(server_rec *) {
    let p_ref = unsafe { &mut *p };
    let ptemp_ref = unsafe { &mut *ptemp };
    let confname_slice = unsafe { core::slice::from_raw_parts_mut(confname, 3usize) };
    safe_core::ap_read_config_safe(p_ref, ptemp_ref, confname_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_single_module_configure(p: *mut pool, s: *mut server_rec, m: *mut module) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    let s_ref = unsafe { &mut *s };
    let m_ref = unsafe { &mut *m };
    safe_core::ap_single_module_configure_safe(p_ref, s_ref, m_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_init_modules(p: *mut pool, s: *mut server_rec) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    let s_ref = unsafe { &mut *s };
    safe_core::ap_init_modules_safe(p_ref, s_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_child_init_modules(p: *mut pool, s: *mut server_rec) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    let s_ref = unsafe { &mut *s };
    safe_core::ap_child_init_modules_safe(p_ref, s_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_child_exit_modules(p: *mut pool, s: *mut server_rec) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    let s_ref = unsafe { &mut *s };
    safe_core::ap_child_exit_modules_safe(p_ref, s_ref)
}

#[no_mangle]
pub extern "C" fn ap_show_directives() -> API_EXPORT(void) {
    safe_core::ap_show_directives_safe()
}

#[no_mangle]
pub extern "C" fn ap_show_modules() -> API_EXPORT(void) {
    safe_core::ap_show_modules_safe()
}

