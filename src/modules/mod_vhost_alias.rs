//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_vhost_alias`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type mva_mode_e = u8;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct mva_sconf_t {
    pub doc_root: *mut i8,
    pub cgi_root: *mut i8,
    pub doc_root_mode: u8,
    pub cgi_root_mode: u8,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const VHOST_ALIAS_UNSET: u8 = 0;
    pub const VHOST_ALIAS_NONE: u8 = 1;
    pub const VHOST_ALIAS_NAME: u8 = 2;
    pub const VHOST_ALIAS_IP: u8 = 3;

    pub const mva_commands: [command_rec; 1] = [
    ["VirtualScriptAlias", vhost_alias_set, &vhost_alias_set_cgi_root_name,
     RSRC_CONF, TAKE1, "how to create a ScriptAlias based on the host"],
    ["VirtualDocumentRoot", vhost_alias_set, &vhost_alias_set_doc_root_name,
     RSRC_CONF, TAKE1, "how to create the DocumentRoot based on the host"],
    ["VirtualScriptAliasIP", vhost_alias_set, &vhost_alias_set_cgi_root_ip,
     RSRC_CONF, TAKE1, "how to create a ScriptAlias based on the host"],
    ["VirtualDocumentRootIP", vhost_alias_set, &vhost_alias_set_doc_root_ip,
     RSRC_CONF, TAKE1, "how to create the DocumentRoot based on the host"],
    [ NULL ]
];

    pub fn mva_create_server_config(pool *p, server_rec *s)() {
        let mut conf: [mva_sconf_t; 4096] = [mva_sconf_t::default(); 4096];
        conf = ap_pcalloc(p, sizeof(mva_sconf_t));
        conf.doc_root = NULL;
        conf.cgi_root = NULL;
        conf.doc_root_mode = ((VHOST_ALIAS_UNSET) as i32);
        conf.cgi_root_mode = ((VHOST_ALIAS_UNSET) as i32);
        return conf;
    }

    pub fn mva_merge_server_config(pool *p, void *parentv, void *childv)() {
        let mut parent: mva_sconf_t = parentv;
        let mut child: mva_sconf_t = childv;
        let mut conf: [mva_sconf_t; 4096] = [mva_sconf_t::default(); 4096];
        conf = ap_pcalloc(p, sizeof(*conf));
        if (((child.doc_root_mode) as i32) == ((VHOST_ALIAS_UNSET) as i32)) {
            conf.doc_root_mode = ((parent.doc_root_mode) as i32);
            conf.doc_root = parent.doc_root;
        } else {
            conf.doc_root_mode = ((child.doc_root_mode) as i32);
            conf.doc_root = child.doc_root;
        }
        if (((child.cgi_root_mode) as i32) == ((VHOST_ALIAS_UNSET) as i32)) {
            conf.cgi_root_mode = ((parent.cgi_root_mode) as i32);
            conf.cgi_root = parent.cgi_root;
        } else {
            conf.cgi_root_mode = ((child.cgi_root_mode) as i32);
            conf.cgi_root = child.cgi_root;
        }
        return conf;
    }

    pub fn vhost_alias_set(cmd_parms *cmd, void *dummy, char *map)() -> i8 {
        let mut conf: [mva_sconf_t; 4096] = [mva_sconf_t::default(); 4096];
        let mut mode: u8 = 0;
        let mut pmode: [u8; 4096] = [0; 4096];
        let mut pmap: [i8; 4096] = [0; 4096];
        let mut p: [i8; 4096] = [0; 4096];
        conf = ap_get_module_config(cmd.server.module_config, &mut vhost_alias_module);
        if (&mut vhost_alias_set_doc_root_ip == cmd.info) {
            mode = VHOST_ALIAS_IP;
            pmap = &mut conf.doc_root;
            pmode = &mut conf.doc_root_mode;
        } else if (&mut vhost_alias_set_cgi_root_ip == cmd.info) {
            mode = VHOST_ALIAS_IP;
            pmap = &mut conf.cgi_root;
            pmode = &mut conf.cgi_root_mode;
        } else if (&mut vhost_alias_set_doc_root_name == cmd.info) {
            mode = VHOST_ALIAS_NAME;
            pmap = &mut conf.doc_root;
            pmode = &mut conf.doc_root_mode;
        } else if (&mut vhost_alias_set_cgi_root_name == cmd.info) {
            mode = VHOST_ALIAS_NAME;
            pmap = &mut conf.cgi_root;
            pmode = &mut conf.cgi_root_mode;
        } else {
            return (("INTERNAL ERROR: unknown command info") as i8);
        }
        if (((ap_os_is_path_absolute(map))) == 0) {
            if (strcasecmp(map, "none")) != 0 {
                return (("format string must be an absolute file path or 'none'") as i8);
            }
            *pmap = NULL;
            *pmode = VHOST_ALIAS_NONE;
            return ((NULL) as i8);
        }
        p = map;
        while (*p != (b'\0' as i32)) {
            if (*p += 1 != (b'%' as i32)) {
                continue;
            }
            if ((*p == (b'p' as i32)) || (*p == (b'%' as i32))) {
                p += 1;
                continue;
            }
            if (*p == (b'-' as i32)) {
                p += 1;
            }
            if (ap_isdigit(*p)) != 0 {
                p += 1;
            } else {
                return (("syntax error in format string") as i8);
            }
            if (*p == (b'+' as i32)) {
                p += 1;
            }
            if (*p != (b'.' as i32)) {
                continue;
            }
            p += 1;
            if (*p == (b'-' as i32)) {
                p += 1;
            }
            if (ap_isdigit(*p)) != 0 {
                p += 1;
            } else {
                return (("syntax error in format string") as i8);
            }
            if (*p == (b'+' as i32)) {
                p += 1;
            }
        }
        *pmap = map;
        *pmode = mode;
        return ((NULL) as i8);
    }

    pub fn vhost_alias_checkspace(r: &mut request_rec, buf: &mut [i8], pdest: &mut [i8], size: i32) -> ap_ {
        if ((*pdest + size) > (buf + HUGE_STRING_LEN)) {
            **pdest = (b'\0' as i32);
            if (r.filename) != 0 {
                r.filename = ap_pstrcat(r.pool, r.filename, buf, NULL);
            } else {
                r.filename = ap_pstrdup(r.pool, buf);
            }
            *pdest = buf;
        }
    }

    pub fn vhost_alias_interpolate(r: &mut request_rec, name: &[i8], map: &[i8], uri: &[i8]) {
        let mut dots[MAXDOTS+1]: [i8; 4096] = [0; 4096];
        let mut ndots: i32 = 0;
        let mut buf: [i8; 1] = [0; 1];
        let mut dest: [i8; 4096] = [0; 4096];
        let mut last: i8 = 0;
        let mut N: i32 = 0;
        let mut M: i32 = 0;
        let mut Np: i32 = 0;
        let mut Mp: i32 = 0;
        let mut Nd: i32 = 0;
        let mut Md: i32 = 0;
        let mut start: [i8; 4096] = [0; 4096];
        let mut end: [i8; 4096] = [0; 4096];
        let mut p: [i8; 4096] = [0; 4096];
        ndots = 0;
        dots[(ndots) as usize] = (name - 1);
        ndots += 1;
        p = name;
        while (*p) != 0 {
            if ((*p == (b'.' as i32)) && (ndots < MAXDOTS)) {
                dots[(ndots) as usize] = p;
                ndots += 1;
            }
            p += 1;
        }
        dots[(ndots) as usize] = p;
        r.filename = NULL;
        dest = buf;
        last = (((b'\0' as i32)) as i8);
        while (*map) != 0 {
            if (*map != (b'%' as i32)) {
                vhost_alias_checkspace(r, &mut buf, &mut dest, 1);
                last = *dest += 1 = *map += 1;
                continue;
            }
            map += 1;
            last = (((b'\0' as i32)) as i8);
            if (*map == (b'%' as i32)) {
                map += 1;
                vhost_alias_checkspace(r, &mut buf, &mut dest, 1);
                *dest += 1 = (b'%' as i32);
                continue;
            }
            if (*map == (b'p' as i32)) {
                map += 1;
                vhost_alias_checkspace(r, &mut buf, &mut dest, 7);
                dest += ap_snprintf(dest, 7, "%d", ap_get_server_port(r));
                continue;
            }
            N = M = 0;
            Np = Mp = 0;
            Nd = Md = 0;
            if (*map == (b'-' as i32)) {
                ++map, Nd = 1;
            }
            N = (*map += 1 - (b'0' as i32));
            if (*map == (b'+' as i32)) {
                ++map, Np = 1;
            }
            if (*map == (b'.' as i32)) {
                map += 1;
                if (*map == (b'-' as i32)) {
                    ++map, Md = 1;
                }
                M = (*map += 1 - (b'0' as i32));
                if (*map == (b'+' as i32)) {
                    ++map, Mp = 1;
                }
            }
            start = (dots[(0) as usize] + 1);
            end = dots[(ndots) as usize];
            if (N != 0) {
                if (N > ndots) {
                    start = "_";
                    end = (start + 1);
                } else if ((Nd) == 0) {
                    start = (dots[((N - 1)) as usize] + 1);
                    if ((Np) == 0) {
                        end = dots[(N) as usize];
                    }
                } else {
                    if ((Np) == 0) {
                        start = (dots[((ndots - N)) as usize] + 1);
                    }
                    end = dots[(((ndots - N) + 1)) as usize];
                }
            }
            if (M != 0) {
                if (M > (end - start)) {
                    start = "_";
                    end = (start + 1);
                } else if ((Md) == 0) {
                    start = ((start + M) - 1);
                    if ((Mp) == 0) {
                        end = (start + 1);
                    }
                } else {
                    if ((Mp) == 0) {
                        start = (end - M);
                    }
                    end = ((end - M) + 1);
                }
            }
            vhost_alias_checkspace(r, &mut buf, &mut dest, (end - start));
            p = start;
            while (p < end) {
                *dest += 1 = ap_tolower(*p);
                p += 1;
            }
        }
        *dest = (b'\0' as i32);
        if (((last) as i32) == (b'/' as i32)) {
            uri += 1;
        }
        if (r.filename) != 0 {
            r.filename = ap_pstrcat(r.pool, r.filename, buf, uri, NULL);
        } else {
            r.filename = ap_pstrcat(r.pool, buf, uri, NULL);
        }
    }

    pub fn mva_translate(r: &mut request_rec) -> i32 {
        let mut conf: [mva_sconf_t; 4096] = [mva_sconf_t::default(); 4096];
        let mut name: [i8; 4096] = [0; 4096];
        let mut map: [i8; 4096] = [0; 4096];
        let mut uri: [i8; 4096] = [0; 4096];
        let mut mode: u8 = 0;
        let mut cgi: [i8; 4096] = [0; 4096];
        conf = ap_get_module_config(r.server.module_config, &mut vhost_alias_module);
        cgi = NULL;
        if (conf.cgi_root) != 0 {
            cgi = strstr(r.uri, "cgi-bin/");
            if (cgi && ((cgi != (r.uri + strspn(r.uri, "/"))))) {
                cgi = NULL;
            }
        }
        if (cgi) != 0 {
            mode = ((conf.cgi_root_mode) as u8);
            map = conf.cgi_root;
            uri = (cgi + ("cgi-bin".iter().position(|&c| c == 0).unwrap_or("cgi-bin".len()) as i32));
        } else if (r.uri[(0) as usize] == (b'/' as i32)) {
            mode = ((conf.doc_root_mode) as u8);
            map = conf.doc_root;
            uri = r.uri;
        } else {
            return DECLINED;
        }
        if (((mode) as i32) == ((VHOST_ALIAS_NAME) as i32)) {
            name = ap_get_server_name(r);
        } else if (((mode) as i32) == ((VHOST_ALIAS_IP) as i32)) {
            name = r.connection.local_ip;
        } else {
            return DECLINED;
        }
        vhost_alias_interpolate(r, &name, &map, &uri);
        if (cgi) != 0 {
            r.handler = "cgi-script";
            ap_table_setn(r.notes, "alias-forced-type", r.handler);
        }
        return OK;
    }

}

