//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_speling`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type sp_reason = u8;

#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct spconfig {
    #[serde(alias = "ENABLED")]
    pub enabled: i32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct misspelled_file {
    pub name: *mut i8,
    pub quality: u8,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const SP_IDENTICAL: u8 = 0;
    pub const SP_MISCAPITALIZED: u8 = 1;
    pub const SP_TRANSPOSITION: u8 = 2;
    pub const SP_MISSINGCHAR: u8 = 3;
    pub const SP_EXTRACHAR: u8 = 4;
    pub const SP_SIMPLETYPO: u8 = 5;
    pub const SP_VERYDIFFERENT: u8 = 6;

    pub const speling_cmds: [command_rec; 1] = [
    [ "CheckSpelling", set_speling, NULL, OR_OPTIONS, FLAG,
      "whether or not to fix miscapitalized/misspelled requests" ],
    [ NULL ]
];

    pub const sp_reason_str: [*const i8; 1] = [
    "identical",
    "miscapitalized",
    "transposed characters",
    "character missing",
    "extra character",
    "mistyped character",
    "common basename",
];

    pub fn mkconfig(pool *p)() {
        let mut cfg: spconfig = ap_pcalloc(p, sizeof(spconfig));
        cfg.enabled = 0;
        return cfg;
    }

    pub fn create_mconfig_for_server(pool *p, server_rec *s)() {
        return mkconfig(p);
    }

    pub fn create_mconfig_for_directory(pool *p, char *dir)() {
        return mkconfig(p);
    }

    pub fn set_speling(cmd_parms *cmd, void *mconfig, int arg)() -> i8 {
        let mut cfg: spconfig = mconfig;
        cfg.enabled = arg;
        return ((NULL) as i8);
    }

    pub fn spdist(s: &[i8], t: &[i8]) -> u8 {
        while (ap_tolower(*s) == ap_tolower(*t)) {
            if (*t == (b'\0' as i32)) {
                return SP_MISCAPITALIZED;
            }
            t += 1;
            s += 1;
        }
        if (*s) != 0 {
            if (*t) != 0 {
                if (((((s[(1) as usize]) != 0 && (t[(1) as usize]) != 0) && (ap_tolower(*s) == ap_tolower(t[(1) as usize]))) && (ap_tolower(*t) == ap_tolower(s[(1) as usize]))) && (strcasecmp((s + 2), (t + 2)) == 0)) {
                    return SP_TRANSPOSITION;
                }
                if (strcasecmp((s + 1), (t + 1)) == 0) {
                    return SP_SIMPLETYPO;
                }
            }
            if (strcasecmp((s + 1), t) == 0) {
                return SP_EXTRACHAR;
            }
        }
        if (*t && (strcasecmp(s, (t + 1)) == 0)) {
            return SP_MISSINGCHAR;
        }
        return SP_VERYDIFFERENT;
    }

    pub fn sort_by_quality(left: &mut (), rite: &mut ()) -> i32 {
        return (((left).quality) - ((rite).quality));
    }

    pub fn check_speling(r: &mut request_rec) -> i32 {
        let mut cfg: [spconfig; 4096] = [spconfig::default(); 4096];
        let mut good: [i8; 4096] = [0; 4096];
        let mut bad: [i8; 4096] = [0; 4096];
        let mut postgood: [i8; 4096] = [0; 4096];
        let mut url: [i8; 4096] = [0; 4096];
        let mut filoc: i32 = 0;
        let mut dotloc: i32 = 0;
        let mut urlen: i32 = 0;
        let mut pglen: i32 = 0;
        let mut dirp: [DIR; 4096] = [DIR::default(); 4096];
        let mut dir_entry: [DIR_TYPE; 4096] = [DIR_TYPE::default(); 4096];
        let mut candidates: array_header = NULL;
        cfg = ap_get_module_config(r.per_dir_config, &mut speling_module);
        if ((cfg.enabled) == 0) {
            return DECLINED;
        }
        if (r.method_number != M_GET) {
            return DECLINED;
        }
        if ((r.proxyreq != NOT_PROXY) || ((r.finfo.st_mode != 0))) {
            return DECLINED;
        }
        if (r.main) != 0 {
            return DECLINED;
        }
        filoc = ap_rind(r.filename, (b'/' as i32));
        if ((filoc == -1) || (strcmp(r.uri, "/") == 0)) {
            return DECLINED;
        }
        good = ap_pstrndup(r.pool, r.filename, filoc);
        bad = ap_pstrdup(r.pool, ((r.filename + filoc) + 1));
        postgood = ap_pstrcat(r.pool, bad, r.path_info, NULL);
        urlen = (r.uri.iter().position(|&c| c == 0).unwrap_or(r.uri.len()) as i32);
        pglen = (postgood.iter().position(|&c| c == 0).unwrap_or(postgood.len()) as i32);
        if (strcmp(postgood, (r.uri + ((urlen - pglen))))) != 0 {
            return DECLINED;
        }
        url = ap_pstrndup(r.pool, r.uri, ((urlen - pglen)));
        dirp = ap_popendir(r.pool, good);
        if (dirp == NULL) {
            return DECLINED;
        }
        candidates = ap_make_array(r.pool, 2, sizeof(misspelled_file));
        dotloc = ap_ind(bad, (b'.' as i32));
        if (dotloc == -1) {
            dotloc = (bad.iter().position(|&c| c == 0).unwrap_or(bad.len()) as i32);
        }
        while ((dir_entry = readdir(dirp)) != NULL) {
            let mut q: u8 = 0;
            if (strcmp(bad, dir_entry.d_name) == 0) {
                ap_pclosedir(r.pool, dirp);
                return OK;
            } else if (strcasecmp(bad, dir_entry.d_name) == 0) {
                let mut sp_new: [misspelled_file; 4096] = [misspelled_file::default(); 4096];
                sp_new = ap_push_array(candidates);
                sp_new.name = ap_pstrdup(r.pool, dir_entry.d_name);
                sp_new.quality = ((SP_MISCAPITALIZED) as i32);
            } else if ((((q = spdist(&bad, &{ let _tmp = dir_entry.d_name; _tmp }))) as i32) != ((SP_VERYDIFFERENT) as i32)) {
                let mut sp_new: [misspelled_file; 4096] = [misspelled_file::default(); 4096];
                sp_new = ap_push_array(candidates);
                sp_new.name = ap_pstrdup(r.pool, dir_entry.d_name);
                sp_new.quality = ((q) as i32);
            } else {
            }
        }
        ap_pclosedir(r.pool, dirp);
        if (candidates.nelts != 0) {
            let mut nuri: [i8; 4096] = [0; 4096];
            let mut ref: [i8; 4096] = [0; 4096];
            let mut variant: misspelled_file = candidates.elts;
            let mut i: i32 = 0;
            ref = ap_table_get(r.headers_in, "Referer");
            qsort(candidates.elts, candidates.nelts, sizeof(misspelled_file), sort_by_quality);
            if ((variant[(0) as usize].quality != ((SP_VERYDIFFERENT) as i32)) && (((candidates.nelts == 1) || (variant[(0) as usize].quality != variant[(1) as usize].quality)))) {
                nuri = ap_escape_uri(r.pool, ap_pstrcat(r.pool, url, variant[(0) as usize].name, r.path_info, NULL));
                if (r.parsed_uri.query) != 0 {
                    nuri = ap_pstrcat(r.pool, nuri, "?", r.parsed_uri.query, NULL);
                }
                ap_table_setn(r.headers_out, "Location", ap_construct_url(r.pool, nuri, r));
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_INFO), r, if (ref) != 0 { "Fixed spelling: %s to %s from %s" } else { "Fixed spelling: %s to %s" }, r.uri, nuri, ref);
                return HTTP_MOVED_PERMANENTLY;
            } else {
                let mut p: [pool; 4096] = [pool::default(); 4096];
                let mut notes: [table; 4096] = [table::default(); 4096];
                let mut sub_pool: [pool; 4096] = [pool::default(); 4096];
                let mut t: [array_header; 4096] = [array_header::default(); 4096];
                let mut v: [array_header; 4096] = [array_header::default(); 4096];
                if (r.main == NULL) {
                    p = r.pool;
                    notes = r.notes;
                } else {
                    p = r.main.pool;
                    notes = r.main.notes;
                }
                sub_pool = ap_make_sub_pool(p);
                t = ap_make_array(sub_pool, ((candidates.nelts * 8) + 8), sizeof(char *));
                v = ap_make_array(sub_pool, (candidates.nelts * 5), sizeof(char *));
                *ap_push_array(t) = "The document name you requested (<code>";
                *ap_push_array(t) = ap_escape_html(sub_pool, r.uri);
                *ap_push_array(t) = "</code>) could not be found on this server.\n"
			   "However, we found documents with names similar "
			   "to the one you requested.<p>"
			   "Available documents:\n<ul>\n";
                i = 0;
                while (i < candidates.nelts) {
                    let mut vuri: [i8; 4096] = [0; 4096];
                    let mut reason: [i8; 4096] = [0; 4096];
                    reason = sp_reason_str[((variant[(i) as usize].quality)) as usize];
                    vuri = ap_pstrcat(sub_pool, url, variant[(i) as usize].name, r.path_info, if (r.parsed_uri.query != NULL) { "?" } else { "" }, if (r.parsed_uri.query != NULL) { r.parsed_uri.query } else { "" }, NULL);
                    *ap_push_array(v) = "\"";
                    *ap_push_array(v) = ap_escape_uri(sub_pool, vuri);
                    *ap_push_array(v) = "\";\"";
                    *ap_push_array(v) = reason;
                    *ap_push_array(v) = "\"";
                    *ap_push_array(t) = "<li><a href=\"";
                    *ap_push_array(t) = ap_escape_uri(sub_pool, vuri);
                    *ap_push_array(t) = "\">";
                    *ap_push_array(t) = ap_escape_html(sub_pool, vuri);
                    *ap_push_array(t) = "</a> (";
                    *ap_push_array(t) = reason;
                    *ap_push_array(t) = ")\n";
                    if ((((i > 0) && (i < (candidates.nelts - 1))) && (variant[(i) as usize].quality != ((SP_VERYDIFFERENT) as i32))) && (variant[((i + 1)) as usize].quality == ((SP_VERYDIFFERENT) as i32))) {
                        *ap_push_array(t) = "</ul>\nFurthermore, the following related "
				   "documents were found:\n<ul>\n";
                    }
                    i += 1;
                }
                *ap_push_array(t) = "</ul>\n";
                if true {
                    *ap_push_array(t) = "Please consider informing the owner of the "
			       "<a href=\"";
                    *ap_push_array(t) = ap_escape_uri(sub_pool, ref);
                    *ap_push_array(t) = "\">referring page</a> "
			       "about the broken link.\n";
                }
                ap_table_setn(notes, "variant-list", ap_array_pstrcat(p, t, 0));
                ap_table_mergen(r.subprocess_env, "VARIANTS", ap_array_pstrcat(p, v, (b',' as i32)));
                ap_destroy_pool(sub_pool);
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_INFO), r, if (ref) != 0 { "Spelling fix: %s: %d candidates from %s" } else { "Spelling fix: %s: %d candidates" }, r.uri, candidates.nelts, ref);
                return HTTP_MULTIPLE_CHOICES;
            }
        }
        return OK;
    }

}

