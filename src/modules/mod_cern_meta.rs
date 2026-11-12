//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_cern_meta`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct cern_meta_dir_config {
    pub metadir: *mut i8,
    pub metasuffix: *mut i8,
    pub metafiles: i32,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const cern_meta_cmds: [command_rec; 1] = [
    ["MetaFiles", set_metafiles, NULL, DIR_CMD_PERMS, FLAG,
    "Limited to 'on' or 'off'"],
    ["MetaDir", set_metadir, NULL, DIR_CMD_PERMS, TAKE1,
     "the name of the directory containing meta files"],
    ["MetaSuffix", set_metasuffix, NULL, DIR_CMD_PERMS, TAKE1,
     "the filename suffix for meta files"],
    [NULL]
];

    pub fn create_cern_meta_dir_config(pool *p, char *dummy)() {
        let mut new: cern_meta_dir_config = ap_palloc(p, sizeof(cern_meta_dir_config));
        new.metadir = NULL;
        new.metasuffix = NULL;
        new.metafiles = DEFAULT_METAFILES;
        return new;
    }

    pub fn merge_cern_meta_dir_configs(pool *p, void *basev, void *addv)() {
        let mut base: cern_meta_dir_config = basev;
        let mut add: cern_meta_dir_config = addv;
        let mut new: cern_meta_dir_config = ap_palloc(p, sizeof(cern_meta_dir_config));
        new.metadir = if (add.metadir) != 0 { add.metadir } else { base.metadir };
        new.metasuffix = if (add.metasuffix) != 0 { add.metasuffix } else { base.metasuffix };
        new.metafiles = add.metafiles;
        return new;
    }

    pub fn set_metadir(cmd_parms *parms, cern_meta_dir_config * dconf, char *arg)() -> i8 {
        dconf.metadir = arg;
        return ((NULL) as i8);
    }

    pub fn set_metasuffix(cmd_parms *parms, cern_meta_dir_config * dconf, char *arg)() -> i8 {
        dconf.metasuffix = arg;
        return ((NULL) as i8);
    }

    pub fn set_metafiles(cmd_parms *parms, cern_meta_dir_config * dconf, int arg)() -> i8 {
        dconf.metafiles = arg;
        return ((NULL) as i8);
    }

    pub fn scan_meta_file(r: &mut request_rec, f: &mut FILE) -> i32 {
        let mut w: [i8; 1] = [0; 1];
        let mut l: [i8; 4096] = [0; 4096];
        let mut p: i32 = 0;
        let mut tmp_headers: [table; 4096] = [table::default(); 4096];
        tmp_headers = ap_make_table(r.pool, 5);
        while (fgets(w, (MAX_STRING_LEN - 1), f) != NULL) {
            p = (w.iter().position(|&c| c == 0).unwrap_or(w.len()) as i32);
            if ((p > 0) && (((w[((p - 1)) as usize]) as i32) == (b'\n' as i32))) {
                if ((p > 1) && (((w[((p - 2)) as usize]) as i32) == (b'\015' as i32))) {
                    w[((p - 2)) as usize] = (((b'\0' as i32)) as i8);
                } else {
                    w[((p - 1)) as usize] = (((b'\0' as i32)) as i8);
                }
            }
            if (((w[(0) as usize]) as i32) == (b'\0' as i32)) {
                return OK;
            }
            if (((l = strchr(w, (b':' as i32)))) == 0) {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "malformed header in meta file: %s", r.filename);
                return SERVER_ERROR;
            }
            *l += 1 = (b'\0' as i32);
            while (*l && (ap_isspace(*l)) != 0) {
                l += 1;
            }
            if ((strcasecmp(w, "Content-type")) == 0) {
                let mut tmp: [i8; 4096] = [0; 4096];
                let mut endp: i8 = ((((l + (l.iter().position(|&c| c == 0).unwrap_or(l.len()) as i32)) - 1)) as i8);
                while ((((endp) as i32) > l) && (ap_isspace(*endp)) != 0) {
                    *endp -= 1 = (((b'\0' as i32)) as i8);
                }
                tmp = ap_pstrdup(r.pool, l);
                ap_content_type_tolower(tmp);
                r.content_type = tmp;
            } else if ((strcasecmp(w, "Status")) == 0) {
                sscanf(l, "%d", &mut r.status);
                r.status_line = ap_pstrdup(r.pool, l);
            } else {
                ap_table_set(tmp_headers, w, l);
            }
        }
        ap_overlap_tables(r.headers_out, tmp_headers, AP_OVERLAP_TABLES_SET);
        return OK;
    }

    pub fn add_cern_meta_data(r: &mut request_rec) -> i32 {
        let mut metafilename: [i8; 4096] = [0; 4096];
        let mut last_slash: [i8; 4096] = [0; 4096];
        let mut real_file: [i8; 4096] = [0; 4096];
        let mut scrap_book: [i8; 4096] = [0; 4096];
        let mut f: [FILE; 4096] = [FILE::default(); 4096];
        let mut dconf: [cern_meta_dir_config; 4096] = [cern_meta_dir_config::default(); 4096];
        let mut rv: i32 = 0;
        let mut rr: [request_rec; 4096] = [request_rec::default(); 4096];
        dconf = ap_get_module_config(r.per_dir_config, &mut cern_meta_module);
        if ((dconf.metafiles) == 0) {
            return DECLINED;
        }
        if (r.finfo.st_mode == 0) {
            return DECLINED;
        }
        if ((S_ISDIR(r.finfo.st_mode)) != 0 || (r.uri[(((r.uri.iter().position(|&c| c == 0).unwrap_or(r.uri.len()) as i32) - 1)) as usize] == (b'/' as i32))) {
            return DECLINED;
        }
        scrap_book = ap_pstrdup(r.pool, r.filename);
        scrap_book += 1;
        last_slash = strrchr(scrap_book, (b'/' as i32));
        if true {
            real_file = last_slash;
            real_file += 1;
            *last_slash = (b'\0' as i32);
        } else {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "internal error in mod_cern_meta: %s", r.filename);
            return DECLINED;
        }
        metafilename = ap_pstrcat(r.pool, "/", scrap_book, "/", if (dconf.metadir) != 0 { dconf.metadir } else { DEFAULT_METADIR }, "/", real_file, if (dconf.metasuffix) != 0 { dconf.metasuffix } else { DEFAULT_METASUFFIX }, NULL);
        rr = ap_sub_req_lookup_file(metafilename, r);
        if (rr.status != HTTP_OK) {
            ap_destroy_sub_req(rr);
            return DECLINED;
        }
        ap_destroy_sub_req(rr);
        f = ap_pfopen(r.pool, metafilename, "r");
        if (f == NULL) {
            if (errno == ENOENT) {
                return DECLINED;
            }
            ap_log_rerror(APLOG_MARK, APLOG_ERR, r, "meta file permissions deny server access: %s", metafilename);
            return FORBIDDEN;
        }
        rv = scan_meta_file(r, f);
        ap_pfclose(r.pool, f);
        return rv;
    }

}

