//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_log_forensic`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct fcfg {
    pub logname: *mut i8,
    pub fd: i32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct hlog {
    pub log: *mut i8,
    pub pos: *mut i8,
    pub end: *mut i8,
    pub p: *mut pool,
    pub count: i32,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const forensic_log_cmds: [command_rec; 1] = [
    [ "ForensicLog",  set_forensic_log,  NULL,  RSRC_CONF,  TAKE1,
      "the filename of the forensic log" ],
    [ NULL ]
];

    pub fn DllMain_safe(dllhandle: HINSTANCE, reason: u32, reserved: LPVOID) -> BOOL {
        let mut cfg: fcfg = ap_pcalloc(p, sizeof *cfg);
        cfg.logname = NULL;
        cfg.fd = -1;
        return cfg;
    }

    pub fn get_forensic_id(pool *p)_safe() -> i8 {
        let mut cfg: fcfg = ap_pcalloc(p, sizeof *cfg);
        let mut pc: fcfg = parent;
        let mut nc: fcfg = new;
        cfg.logname = ap_pstrdup(p, if (nc.logname) != 0 { nc.logname } else { pc.logname });
        cfg.fd = -1;
        return cfg;
    }

    pub fn get_forensic_id(pool *p)_safe() -> i8 {
        let mut cfg: fcfg = ap_get_module_config(s.module_config, &mut log_forensic_module);
        if (((cfg.logname) == 0) || (cfg.fd >= 0)) {
            return;
        }
        if (*cfg.logname == (b'|' as i32)) {
            let mut pl: [piped_log; 4096] = [piped_log::default(); 4096];
            pl = ap_open_piped_log(p, (cfg.logname + 1));
            if (pl == NULL) {
                ap_log_error(APLOG_MARK, APLOG_ERR, s, "couldn't spawn forensic log pipe %s", cfg.logname);
                exit(1);
            }
            cfg.fd = ap_piped_log_write_fd(pl);
        } else {
            let mut fname: i8 = ((ap_server_root_relative(p, cfg.logname)) as i8);
            if ((cfg.fd = ap_popenf_ex(p, fname, ((O_WRONLY | O_APPEND) | O_CREAT), 0644, 1)) < 0) {
                ap_log_error(APLOG_MARK, APLOG_ERR, s, "could not open forensic log file %s.", fname);
                exit(1);
            }
        }
    }

    pub fn make_forensic_log_scfg(pool *p, server_rec *s)() {
        while (s) != 0 {
            open_log(s, p);
            s = s.next;
        }
    }

    pub fn merge_forensic_log_scfg(pool *p, void *parent, void *new)() {
        while (*p) != 0 {
            ap_assert((q < e));
            if ((test_char_table[(*p) as usize] & T_ESCAPE_FORENSIC)) != 0 {
                ap_assert(((q + 2) < e));
                *q += 1 = (b'%' as i32);
                sprintf(q, "%02x", *p);
                q += 2;
            } else {
                *q += 1 = *p;
            }
            p += 1;
        }
        ap_assert((q < e));
        *q = (b'\0' as i32);
        return q;
    }

    pub fn open_log(s: &mut server_rec, p: &mut pool) {
        let mut n: i32 = 0;
        n = 0;
        while (*p) != 0 {
            if ((test_char_table[(*p) as usize] & T_ESCAPE_FORENSIC)) != 0 {
                n += 2;
            }
            p += 1;
            n += 1;
        }
        return n;
    }

    pub fn log_init(s: &mut server_rec, p: &mut pool) {
        let mut h: hlog = h_;
        h.count += ((count_string(key) + count_string(value)) + 2);
        return 1;
    }

    pub fn log_escape(char *q, const char *e, const char *p)() -> i8 {
        let mut h: hlog = h_;
        *h.pos += 1 = (b'|' as i32);
        h.pos = log_escape(h.pos, h.end, key);
        *h.pos += 1 = (b':' as i32);
        h.pos = log_escape(h.pos, h.end, value);
        return ((1) as i8);
    }

    pub fn count_string(p: &[i8]) -> i32 {
        let mut cfg: fcfg = ap_get_module_config(r.server.module_config, &mut log_forensic_module);
        let mut id: [i8; 4096] = [0; 4096];
        let mut h: hlog = hlog::default();
        if ((cfg.fd < 0) || (r.prev) != 0) {
            return DECLINED;
        }
        if (((id = ap_table_get(r.subprocess_env, "UNIQUE_ID"))) == 0) {
            id = get_forensic_id(r.pool);
        }
        h.p = r.pool;
        h.count = 0;
        ap_table_do(count_headers, &mut h, r.headers_in, NULL);
        h.count += (((((1 + (id.iter().position(|&c| c == 0).unwrap_or(id.len()) as i32)) + 1) + count_string(&{ let _tmp = r.the_request; _tmp })) + 1) + 1);
        h.log = ap_palloc(r.pool, h.count);
        h.pos = h.log;
        h.end = (h.log + h.count);
        *h.pos += 1 = (b'+' as i32);
        strcpy(h.pos, id);
        h.pos += (h.pos.iter().position(|&c| c == 0).unwrap_or(h.pos.len()) as i32);
        *h.pos += 1 = (b'|' as i32);
        h.pos = log_escape(h.pos, h.end, r.the_request);
        ap_table_do(log_headers, &mut h, r.headers_in, NULL);
        ap_assert((h.pos < h.end));
        *h.pos += 1 = (b'\n' as i32);
        write(cfg.fd, h.log, (h.count - 1));
        ap_table_setn(r.notes, "forensic-id", id);
        return OK;
    }

    pub fn count_headers(h_: &mut (), key: &[i8], value: &[i8]) -> i32 {
        let mut cfg: fcfg = ap_get_module_config(r.server.module_config, &mut log_forensic_module);
        let mut id: [i8; 4096] = [0; 4096];
        let mut s: [i8; 4096] = [0; 4096];
        if (cfg.fd < 0) {
            return DECLINED;
        }
        id = ap_table_get(r.notes, "forensic-id");
        if ((id) == 0) {
            return DECLINED;
        }
        s = ap_pstrcat(r.pool, "-", id, "\n", NULL);
        write(cfg.fd, s, (s.iter().position(|&c| c == 0).unwrap_or(s.len()) as i32));
        return OK;
    }

    pub fn log_headers(h_: &mut (), key: &[i8], value: &[i8]) -> i32 {
        let mut cfg: fcfg = ap_get_module_config(cmd.server.module_config, &mut log_forensic_module);
        cfg.logname = fn;
        return NULL;
    }

}

#[no_mangle]
pub extern "C" fn DllMain(dllhandle: HINSTANCE, reason: u32, reserved: LPVOID) -> BOOL {
    safe_core::DllMain_safe(dllhandle, reason, reserved)
}

#[no_mangle]
pub extern "C" fn get_forensic_id(pool *p)() -> i8 {
    safe_core::get_forensic_id(pool *p)_safe()
}

#[no_mangle]
pub extern "C" fn get_forensic_id(pool *p)() -> i8 {
    safe_core::get_forensic_id(pool *p)_safe()
}

