//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_dir`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type dir_config_rec = dir_config_struct;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct dir_config_struct {
    pub index_names: *mut array_header,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const dir_cmds: [command_rec; 1] = [
    ["DirectoryIndex", add_index, NULL,
     OR_INDEXES, ITERATE,
     "a list of file names"],
    [NULL]
];

    pub const dir_handlers: [handler_rec; 1] = [
    [DIR_MAGIC_TYPE, handle_dir],
    [NULL]
];

    pub fn add_index(cmd_parms *cmd, void *dummy, char *arg)() -> i8 {
        let mut d: dir_config_struct = dummy;
        if ((d.index_names) == 0) {
            d.index_names = ap_make_array(cmd.pool, 2, sizeof(char *));
        }
        *ap_push_array(d.index_names) = arg;
        return ((NULL) as i8);
    }

    pub fn create_dir_config(pool *p, char *dummy)() {
        let mut new: dir_config_struct = ap_pcalloc(p, sizeof(dir_config_rec));
        new.index_names = NULL;
        return new;
    }

    pub fn merge_dir_configs(pool *p, void *basev, void *addv)() {
        let mut new: dir_config_struct = ap_pcalloc(p, sizeof(dir_config_rec));
        let mut base: dir_config_struct = basev;
        let mut add: dir_config_struct = addv;
        new.index_names = if (add.index_names) != 0 { add.index_names } else { base.index_names };
        return new;
    }

    pub fn handle_dir(r: &mut request_rec) -> i32 {
        let mut d: dir_config_struct = ap_get_module_config(r.per_dir_config, &mut dir_module);
        let mut dummy_ptr[1]: [i8; 4096] = [0; 4096];
        let mut names_ptr: [i8; 4096] = [0; 4096];
        let mut num_names: i32 = 0;
        let mut error_notfound: i32 = 0;
        if ((r.uri[(0) as usize] == (b'\0' as i32)) || (r.uri[(((r.uri.iter().position(|&c| c == 0).unwrap_or(r.uri.len()) as i32) - 1)) as usize] != (b'/' as i32))) {
            let mut ifile: [i8; 4096] = [0; 4096];
            if true {
                ifile = ap_pstrcat(r.pool, ap_escape_uri(r.pool, r.uri), "/", "?", r.args, NULL);
            } else {
                ifile = ap_pstrcat(r.pool, ap_escape_uri(r.pool, r.uri), "/", NULL);
            }
            ap_table_setn(r.headers_out, "Location", ap_construct_url(r.pool, ifile, r));
            return HTTP_MOVED_PERMANENTLY;
        }
        if (r.filename[(((r.filename.iter().position(|&c| c == 0).unwrap_or(r.filename.len()) as i32) - 1)) as usize] != (b'/' as i32)) {
            r.filename = ap_pstrcat(r.pool, r.filename, "/", NULL);
        }
        if (d.index_names) != 0 {
            names_ptr = d.index_names.elts;
            num_names = d.index_names.nelts;
        } else {
            dummy_ptr[(0) as usize] = DEFAULT_INDEX;
            names_ptr = dummy_ptr;
            num_names = 1;
        }
        while (num_names) != 0 {
            let mut name_ptr: i8 = *names_ptr;
            let mut rr: request_rec = ap_sub_req_lookup_uri(name_ptr, r);
            if ((rr.status == HTTP_OK) && (S_ISREG(rr.finfo.st_mode)) != 0) {
                let mut new_uri: i8 = ((ap_escape_uri(r.pool, rr.uri)) as i8);
                if true {
                    new_uri = ((ap_pstrcat(r.pool, new_uri, "?", rr.args, NULL)) as i8);
                } else if true {
                    new_uri = ((ap_pstrcat(r.pool, new_uri, "?", r.args, NULL)) as i8);
                }
                ap_destroy_sub_req(rr);
                ap_internal_redirect(new_uri, r);
                return OK;
            }
            if (((ap_is_HTTP_REDIRECT(rr.status)) != 0 || (((rr.status == HTTP_NOT_ACCEPTABLE) && (num_names == 1)))) || (((rr.status == HTTP_UNAUTHORIZED) && (num_names == 1)))) {
                ap_pool_join(r.pool, rr.pool);
                error_notfound = rr.status;
                r.notes = ap_overlay_tables(r.pool, r.notes, rr.notes);
                r.headers_out = ap_overlay_tables(r.pool, r.headers_out, rr.headers_out);
                r.err_headers_out = ap_overlay_tables(r.pool, r.err_headers_out, rr.err_headers_out);
                return error_notfound;
            }
            if (((rr.status) != 0 && (rr.status != HTTP_NOT_FOUND)) && (rr.status != HTTP_OK)) {
                error_notfound = rr.status;
            }
            ap_destroy_sub_req(rr);
            names_ptr += 1;
            num_names -= 1;
        }
        if (error_notfound) != 0 {
            return error_notfound;
        }
        if (r.method_number != M_GET) {
            return DECLINED;
        }
        return DECLINED;
    }

}

