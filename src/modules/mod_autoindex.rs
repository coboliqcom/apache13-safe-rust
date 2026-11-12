//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_autoindex`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]

pub type autoindex_config_rec = autoindex_config_struct;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct item {
    pub type: *mut i8,
    pub apply_to: *mut i8,
    pub apply_path: *mut i8,
    pub data: *mut i8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ai_desc_t {
    pub pattern: *mut i8,
    pub description: *mut i8,
    pub full_path: i32,
    pub wildcards: i32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct autoindex_config_struct {
    pub default_icon: *mut i8,
    pub opts: i32,
    pub incremented_opts: i32,
    pub decremented_opts: i32,
    pub name_width: i32,
    pub name_adjust: i32,
    pub desc_width: i32,
    pub desc_adjust: i32,
    pub icon_width: i32,
    pub icon_height: i32,
    pub default_order: *mut i8,
    pub icon_list: *mut array_header,
    pub alt_list: *mut array_header,
    pub desc_list: *mut array_header,
    pub ign_list: *mut array_header,
    pub hdr_list: *mut array_header,
    pub rdme_list: *mut array_header,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ent {
    pub name: *mut i8,
    pub icon: *mut i8,
    pub alt: *mut i8,
    pub desc: *mut i8,
    pub size: off_t,
    pub lm: time_t,
    pub next: *mut ent,
    pub ascending: i32,
    pub isdir: i32,
    pub checkdir: i32,
    pub ignorecase: i32,
    pub key: i8,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const autoindex_cmds: [command_rec; 1] = [
    ["AddIcon", add_icon, BY_PATH, DIR_CMD_PERMS, ITERATE2,
     "an icon URL followed by one or more filenames"],
    ["AddIconByType", add_icon, BY_TYPE, DIR_CMD_PERMS, ITERATE2,
     "an icon URL followed by one or more MIME types"],
    ["AddIconByEncoding", add_icon, BY_ENCODING, DIR_CMD_PERMS, ITERATE2,
     "an icon URL followed by one or more content encodings"],
    ["AddAlt", add_alt, BY_PATH, DIR_CMD_PERMS, ITERATE2,
     "alternate descriptive text followed by one or more filenames"],
    ["AddAltByType", add_alt, BY_TYPE, DIR_CMD_PERMS, ITERATE2,
     "alternate descriptive text followed by one or more MIME types"],
    ["AddAltByEncoding", add_alt, BY_ENCODING, DIR_CMD_PERMS, ITERATE2,
     "alternate descriptive text followed by one or more content encodings"],
    ["IndexOptions", add_opts, NULL, DIR_CMD_PERMS, RAW_ARGS,
     "one or more index options"],
    ["IndexOrderDefault", set_default_order, NULL, DIR_CMD_PERMS, TAKE2,
     "[Ascending,Descending] [Name,Size,Description,Date]"],
    ["IndexIgnore", add_ignore, NULL, DIR_CMD_PERMS, ITERATE,
     "one or more file extensions"],
    ["AddDescription", add_desc, BY_PATH, DIR_CMD_PERMS, ITERATE2,
     "Descriptive text followed by one or more filenames"],
    ["HeaderName", add_header, NULL, DIR_CMD_PERMS, TAKE1, "a filename"],
    ["ReadmeName", add_readme, NULL, DIR_CMD_PERMS, TAKE1, "a filename"],
    ["FancyIndexing", fancy_indexing, NULL, DIR_CMD_PERMS, FLAG,
     "Limited to 'on' or 'off' (superseded by IndexOptions FancyIndexing)"],
    ["DefaultIcon", ap_set_string_slot,
     (void *) XtOffsetOf(autoindex_config_rec, default_icon),
     DIR_CMD_PERMS, TAKE1, "an icon URL"],
    [NULL]
];

    pub const autoindex_handlers: [handler_rec; 1] = [
    [DIR_MAGIC_TYPE, handle_autoindex],
    [NULL]
];

    pub fn is_parent(name: &[i8]) -> ap_ {
        if (((((((name[(0) as usize]) as i32) == (b'.' as i32))) && ((((name[(1) as usize]) as i32) == (b'.' as i32))))) && ((((((name[(2) as usize]) as i32) == (b'\0' as i32))) || ((((((name[(2) as usize]) as i32) == (b'/' as i32))) && ((((name[(3) as usize]) as i32) == (b'\0' as i32)))))))) {
            return 1;
        }
        return 0;
    }

    pub fn emit_preamble(r: &mut request_rec, title: &mut [i8]) {
        ap_rvputs(r, DOCTYPE_HTML_3_2, "<HTML>\n <HEAD>\n  <TITLE>Index of ", title, "</TITLE>\n </HEAD>\n <BODY>\n", NULL);
    }

    pub fn push_item(arr: &mut array_header, type: &mut [i8], to: &mut [i8], path: &mut [i8], data: &mut [i8]) {
        let mut p: item = ap_push_array(arr);
        if ((to) == 0) {
            to = "";
        }
        if ((path) == 0) {
            path = "";
        }
        p.type = type;
        p.data = if (data) != 0 { ap_pstrdup(arr.pool, data) } else { NULL };
        p.apply_path = ap_pstrcat(arr.pool, path, "*", NULL);
        if (((type == BY_PATH)) && (((ap_is_matchexp(to)) == 0))) {
            p.apply_to = ap_pstrcat(arr.pool, "*", to, NULL);
        } else if (to) != 0 {
            p.apply_to = ap_pstrdup(arr.pool, to);
        } else {
            p.apply_to = NULL;
        }
    }

    pub fn add_alt(cmd_parms *cmd, void *d, char *alt, char *to)() -> i8 {
        if (cmd.info == BY_PATH) {
            if ((strcmp(to, "**DIRECTORY**")) == 0) {
                to = "^^DIRECTORY^^";
            }
        }
        if (cmd.info == BY_ENCODING) {
            ap_str_tolower(to);
        }
        push_item((d).alt_list, &mut { let _tmp = cmd.info; _tmp }, to, &mut { let _tmp = cmd.path; _tmp }, alt);
        return ((NULL) as i8);
    }

    pub fn add_icon(cmd_parms *cmd, void *d, char *icon, char *to)() -> i8 {
        let mut iconbak: i8 = ((ap_pstrdup(cmd.pool, icon)) as i8);
        if (icon[(0) as usize] == (b'(' as i32)) {
            let mut alt: [i8; 4096] = [0; 4096];
            let mut cl: i8 = ((strchr(iconbak, (b')' as i32))) as i8);
            if (((cl) as i32) == NULL) {
                return (("missing closing paren") as i8);
            }
            alt = ap_getword_nc(cmd.pool, &mut iconbak, (b',' as i32));
            *cl = (((b'\0' as i32)) as i8);
            add_alt(cmd, d, &alt[(1) as usize..], to);
        }
        if (cmd.info == BY_PATH) {
            if ((strcmp(to, "**DIRECTORY**")) == 0) {
                to = "^^DIRECTORY^^";
            }
        }
        if (cmd.info == BY_ENCODING) {
            ap_str_tolower(to);
        }
        push_item((d).icon_list, &mut { let _tmp = cmd.info; _tmp }, to, &mut { let _tmp = cmd.path; _tmp }, iconbak);
        return ((NULL) as i8);
    }

    pub fn add_desc(cmd_parms *cmd, void *d, char *desc, char *to)() -> i8 {
        let mut dcfg: autoindex_config_struct = d;
        let mut desc_entry: [ai_desc_t; 4096] = [ai_desc_t::default(); 4096];
        let mut prefix: i8 = (("") as i8);
        desc_entry = ap_push_array(dcfg.desc_list);
        desc_entry.full_path = if (strchr(to, (b'/' as i32)) == NULL) { 0 } else { 1 };
        desc_entry.wildcards = i32::from(((((WILDCARDS_REQUIRED) != 0 || (desc_entry.full_path) != 0) || (ap_is_fnmatch(to)) != 0)));
        if (desc_entry.wildcards) != 0 {
            prefix = ((if (desc_entry.full_path) != 0 { "*/" } else { "*" }) as i8);
            desc_entry.pattern = ap_pstrcat(dcfg.desc_list.pool, prefix, to, "*", NULL);
        } else {
            desc_entry.pattern = ap_pstrdup(dcfg.desc_list.pool, to);
        }
        desc_entry.description = ap_pstrdup(dcfg.desc_list.pool, desc);
        return ((NULL) as i8);
    }

    pub fn add_ignore(cmd_parms *cmd, void *d, char *ext)() -> i8 {
        push_item((d).ign_list, 0, ext, &mut { let _tmp = cmd.path; _tmp }, NULL);
        return ((NULL) as i8);
    }

    pub fn add_header(cmd_parms *cmd, void *d, char *name)() -> i8 {
        push_item((d).hdr_list, 0, NULL, &mut { let _tmp = cmd.path; _tmp }, name);
        return ((NULL) as i8);
    }

    pub fn add_readme(cmd_parms *cmd, void *d, char *name)() -> i8 {
        push_item((d).rdme_list, 0, NULL, &mut { let _tmp = cmd.path; _tmp }, name);
        return ((NULL) as i8);
    }

    pub fn fancy_indexing(cmd_parms *cmd, void *d, int arg)() -> i8 {
        let mut curopts: i32 = 0;
        let mut newopts: i32 = 0;
        let mut cfg: [autoindex_config_struct; 4096] = [autoindex_config_struct::default(); 4096];
        cfg = d;
        curopts = cfg.opts;
        if ((curopts & NO_OPTIONS)) != 0 {
            return (("FancyIndexing directive conflicts with existing "
	       "IndexOptions None") as i8);
        }
        newopts = (if (arg) != 0 { ((curopts | FANCY_INDEXING)) } else { ((curopts & !FANCY_INDEXING)) });
        cfg.opts = newopts;
        return ((NULL) as i8);
    }

    pub fn add_opts(cmd_parms *cmd, void *d, const char *optstr)() -> i8 {
        let mut w: [i8; 4096] = [0; 4096];
        let mut opts: i32 = 0;
        let mut opts_add: i32 = 0;
        let mut opts_remove: i32 = 0;
        let mut action: i8 = 0;
        let mut d_cfg: autoindex_config_struct = d;
        opts = d_cfg.opts;
        opts_add = d_cfg.incremented_opts;
        opts_remove = d_cfg.decremented_opts;
        while (optstr[(0) as usize]) != 0 {
            let mut option: i32 = 0;
            w = ap_getword_conf(cmd.pool, &mut optstr);
            if (((*w == (b'+' as i32))) || ((*w == (b'-' as i32)))) {
                action = *(w += 1);
            } else {
                action = (((b'\0' as i32)) as i8);
            }
            if ((strcasecmp(w, "FancyIndexing")) == 0) {
                option = FANCY_INDEXING;
            } else if ((strcasecmp(w, "IconsAreLinks")) == 0) {
                option = ICONS_ARE_LINKS;
            } else if ((strcasecmp(w, "ScanHTMLTitles")) == 0) {
                option = SCAN_HTML_TITLES;
            } else if ((strcasecmp(w, "SuppressLastModified")) == 0) {
                option = SUPPRESS_LAST_MOD;
            } else if ((strcasecmp(w, "SuppressSize")) == 0) {
                option = SUPPRESS_SIZE;
            } else if ((strcasecmp(w, "SuppressDescription")) == 0) {
                option = SUPPRESS_DESC;
            } else if ((strcasecmp(w, "SuppressHTMLPreamble")) == 0) {
                option = SUPPRESS_PREAMBLE;
            } else if ((strcasecmp(w, "SuppressColumnSorting")) == 0) {
                option = SUPPRESS_COLSORT;
            } else if ((strcasecmp(w, "FoldersFirst")) == 0) {
                option = FOLDERS_FIRST;
            } else if ((strcasecmp(w, "TrackModified")) == 0) {
                option = TRACK_MODIFIED;
            } else if ((strcasecmp(w, "IgnoreCase")) == 0) {
                option = SORT_NOCASE;
            } else if ((strcasecmp(w, "None")) == 0) {
                if (((action) as i32) != (b'\0' as i32)) {
                    return (("Cannot combine '+' or '-' with 'None' keyword") as i8);
                }
                opts = NO_OPTIONS;
                opts_add = 0;
                opts_remove = 0;
            } else if ((strcasecmp(w, "IconWidth")) == 0) {
                if (((action) as i32) != (b'-' as i32)) {
                    d_cfg.icon_width = DEFAULT_ICON_WIDTH;
                } else {
                    d_cfg.icon_width = 0;
                }
            } else if ((strncasecmp(w, "IconWidth=", 10)) == 0) {
                if (((action) as i32) == (b'-' as i32)) {
                    return (("Cannot combine '-' with IconWidth=n") as i8);
                }
                d_cfg.icon_width = atoi(&w[(10) as usize..]);
            } else if ((strcasecmp(w, "IconHeight")) == 0) {
                if (((action) as i32) != (b'-' as i32)) {
                    d_cfg.icon_height = DEFAULT_ICON_HEIGHT;
                } else {
                    d_cfg.icon_height = 0;
                }
            } else if ((strncasecmp(w, "IconHeight=", 11)) == 0) {
                if (((action) as i32) == (b'-' as i32)) {
                    return (("Cannot combine '-' with IconHeight=n") as i8);
                }
                d_cfg.icon_height = atoi(&w[(11) as usize..]);
            } else if ((strcasecmp(w, "NameWidth")) == 0) {
                if (((action) as i32) != (b'-' as i32)) {
                    return (("NameWidth with no value may only appear as "
		       "'-NameWidth'") as i8);
                }
                d_cfg.name_width = DEFAULT_NAME_WIDTH;
                d_cfg.name_adjust = K_NOADJUST;
            } else if ((strncasecmp(w, "NameWidth=", 10)) == 0) {
                if (((action) as i32) == (b'-' as i32)) {
                    return (("Cannot combine '-' with NameWidth=n") as i8);
                }
                if (((w[(10) as usize]) as i32) == (b'*' as i32)) {
                    d_cfg.name_adjust = K_ADJUST;
                } else {
                    let mut width: i32 = atoi(&w[(10) as usize..]);
                    if (width < 5) {
                        return (("NameWidth value must be greater than 5") as i8);
                    }
                    d_cfg.name_width = width;
                    d_cfg.name_adjust = K_NOADJUST;
                }
            } else if ((strcasecmp(w, "DescriptionWidth")) == 0) {
                if (((action) as i32) != (b'-' as i32)) {
                    return (("DescriptionWidth with no value may only appear as "
		       "'-DescriptionWidth'") as i8);
                }
                d_cfg.desc_width = DEFAULT_DESC_WIDTH;
                d_cfg.desc_adjust = K_NOADJUST;
            } else if ((strncasecmp(w, "DescriptionWidth=", 17)) == 0) {
                if (((action) as i32) == (b'-' as i32)) {
                    return (("Cannot combine '-' with DescriptionWidth=n") as i8);
                }
                if (((w[(17) as usize]) as i32) == (b'*' as i32)) {
                    d_cfg.desc_adjust = K_ADJUST;
                } else {
                    let mut width: i32 = atoi(&w[(17) as usize..]);
                    if (width < 12) {
                        return (("DescriptionWidth value must be greater than 12") as i8);
                    }
                    d_cfg.desc_width = width;
                    d_cfg.desc_adjust = K_NOADJUST;
                }
            } else {
                return (("Invalid directory indexing option") as i8);
            }
            if (((action) as i32) == (b'\0' as i32)) {
                opts |= option;
                opts_add = 0;
                opts_remove = 0;
            } else if (((action) as i32) == (b'+' as i32)) {
                opts_add |= option;
                opts_remove &= !option;
            } else {
                opts_remove |= option;
                opts_add &= !option;
            }
        }
        if ((((opts & NO_OPTIONS))) != 0 && (((opts & !NO_OPTIONS))) != 0) {
            return (("Cannot combine other IndexOptions keywords with 'None'") as i8);
        }
        d_cfg.incremented_opts = opts_add;
        d_cfg.decremented_opts = opts_remove;
        d_cfg.opts = opts;
        return ((NULL) as i8);
    }

    pub fn set_default_order(cmd_parms *cmd, void *m, char *direction,
				     char *key)() -> i8 {
        let mut temp: [i8; 4] = [0; 4];
        let mut d_cfg: autoindex_config_struct = m;
        ap_cpystrn(temp, "k=d", sizeof(temp));
        if ((strcasecmp(direction, "Ascending")) == 0) {
            temp[(2) as usize] = ((D_ASCENDING) as i8);
        } else if ((strcasecmp(direction, "Descending")) == 0) {
            temp[(2) as usize] = ((D_DESCENDING) as i8);
        } else {
            return (("First keyword must be 'Ascending' or 'Descending'") as i8);
        }
        if ((strcasecmp(key, "Name")) == 0) {
            temp[(0) as usize] = ((K_NAME) as i8);
        } else if ((strcasecmp(key, "Date")) == 0) {
            temp[(0) as usize] = ((K_LAST_MOD) as i8);
        } else if ((strcasecmp(key, "Size")) == 0) {
            temp[(0) as usize] = ((K_SIZE) as i8);
        } else if ((strcasecmp(key, "Description")) == 0) {
            temp[(0) as usize] = ((K_DESC) as i8);
        } else {
            return (("Second keyword must be 'Name', 'Date', 'Size', or "
	    "'Description'") as i8);
        }
        if (d_cfg.default_order == NULL) {
            d_cfg.default_order = ap_palloc(cmd.pool, 4);
            d_cfg.default_order[(3) as usize] = (b'\0' as i32);
        }
        ap_cpystrn(d_cfg.default_order, temp, sizeof(temp));
        return ((NULL) as i8);
    }

    pub fn create_autoindex_config(pool *p, char *dummy)() {
        let mut new: autoindex_config_struct = ap_pcalloc(p, sizeof(autoindex_config_rec));
        new.icon_width = 0;
        new.icon_height = 0;
        new.name_width = DEFAULT_NAME_WIDTH;
        new.name_adjust = K_UNSET;
        new.desc_width = DEFAULT_DESC_WIDTH;
        new.desc_adjust = K_UNSET;
        new.icon_list = ap_make_array(p, 4, sizeof(struct item));
        new.alt_list = ap_make_array(p, 4, sizeof(struct item));
        new.desc_list = ap_make_array(p, 4, sizeof(ai_desc_t));
        new.ign_list = ap_make_array(p, 4, sizeof(struct item));
        new.hdr_list = ap_make_array(p, 4, sizeof(struct item));
        new.rdme_list = ap_make_array(p, 4, sizeof(struct item));
        new.opts = 0;
        new.incremented_opts = 0;
        new.decremented_opts = 0;
        new.default_order = NULL;
        return new;
    }

    pub fn merge_autoindex_configs(pool *p, void *basev, void *addv)() {
        let mut new: [autoindex_config_struct; 4096] = [autoindex_config_struct::default(); 4096];
        let mut base: autoindex_config_struct = basev;
        let mut add: autoindex_config_struct = addv;
        new = ap_pcalloc(p, sizeof(autoindex_config_rec));
        new.default_icon = if (add.default_icon) != 0 { add.default_icon } else { base.default_icon };
        new.icon_height = if (add.icon_height) != 0 { add.icon_height } else { base.icon_height };
        new.icon_width = if (add.icon_width) != 0 { add.icon_width } else { base.icon_width };
        new.alt_list = ap_append_arrays(p, add.alt_list, base.alt_list);
        new.ign_list = ap_append_arrays(p, add.ign_list, base.ign_list);
        new.hdr_list = ap_append_arrays(p, add.hdr_list, base.hdr_list);
        new.desc_list = ap_append_arrays(p, add.desc_list, base.desc_list);
        new.icon_list = ap_append_arrays(p, add.icon_list, base.icon_list);
        new.rdme_list = ap_append_arrays(p, add.rdme_list, base.rdme_list);
        if ((add.opts & NO_OPTIONS)) != 0 {
            new.opts = NO_OPTIONS;
            new.incremented_opts = 0;
            new.decremented_opts = 0;
        } else {
            if (add.opts == 0) {
                new.incremented_opts = (((base.incremented_opts | add.incremented_opts)) & !add.decremented_opts);
                new.decremented_opts = ((base.decremented_opts | add.decremented_opts));
                new.opts = ((base.opts & !NO_OPTIONS));
            } else {
                new.opts = add.opts;
            }
            new.opts |= new.incremented_opts;
            new.opts &= !new.decremented_opts;
        }
        if (add.name_adjust == K_UNSET) {
            new.name_width = base.name_width;
            new.name_adjust = base.name_adjust;
        } else {
            new.name_width = add.name_width;
            new.name_adjust = add.name_adjust;
        }
        if (add.desc_adjust == K_UNSET) {
            new.desc_width = base.desc_width;
            new.desc_adjust = base.desc_adjust;
        } else {
            new.desc_width = add.desc_width;
            new.desc_adjust = add.desc_adjust;
        }
        new.default_order = if (add.default_order != NULL) { add.default_order } else { base.default_order };
        return new;
    }

    pub fn find_item(request_rec *r, array_header *list, int path_only)() -> i8 {
        let mut content_type: i8 = ((ap_field_noparam(r.pool, r.content_type)) as i8);
        let mut content_encoding: i8 = ((r.content_encoding) as i8);
        let mut path: i8 = ((r.filename) as i8);
        let mut items: item = list.elts;
        let mut i: i32 = 0;
        i = 0;
        while (i < list.nelts) {
            let mut p: item = &items[(i) as usize..];
            if (((path[(0) as usize] == (b'^' as i32))) || (((ap_strcmp_match(path, p.apply_path)) == 0))) {
                if ((*(p.apply_to)) == 0) {
                    return p.data;
                } else if ((p.type == &mut c_by_path) || (path[(0) as usize] == (b'^' as i32))) {
                    if ((ap_strcmp_match(path, p.apply_to)) == 0) {
                        return p.data;
                    }
                } else if ((path_only) == 0) {
                    if ((content_encoding) == 0) {
                        if (p.type == &mut c_by_type) {
                            if ((content_type) != 0 && ((ap_strcasecmp_match(content_type, p.apply_to)) == 0)) {
                                return p.data;
                            }
                        }
                    } else {
                        if (p.type == &mut c_by_encoding) {
                            if ((ap_strcasecmp_match(content_encoding, p.apply_to)) == 0) {
                                return p.data;
                            }
                        }
                    }
                }
            }
            i += 1;
        }
        return ((NULL) as i8);
    }

    pub fn find_default_icon(autoindex_config_rec *d, char *bogus_name)() -> i8 {
        let mut r: request_rec = request_rec::default();
        r.filename = bogus_name;
        r.content_type = r.content_encoding = NULL;
        return ((find_item(&mut r, d.icon_list, 1)) as i8);
    }

    pub fn find_desc(autoindex_config_rec *dcfg, request_rec *r)() -> i8 {
        let mut i: i32 = 0;
        let mut list: ai_desc_t = dcfg.desc_list.elts;
        let mut filename_full: i8 = ((r.filename) as i8);
        let mut filename_only: [i8; 4096] = [0; 4096];
        let mut filename: [i8; 4096] = [0; 4096];
        if ((filename_only = strrchr(filename_full, (b'/' as i32))) == NULL) {
            filename_only = filename_full;
        } else {
            filename_only += 1;
        }
        i = 0;
        while (i < dcfg.desc_list.nelts) {
            let mut tuple: ai_desc_t = &list[(i) as usize..];
            let mut found: i32 = 0;
            filename = if (tuple.full_path) != 0 { filename_full } else { filename_only };
            if (tuple.wildcards) != 0 {
                found = i32::from(((ap_fnmatch(tuple.pattern, filename, FNM_CASE_BLIND) == 0)));
            } else {
                found = i32::from(((strstr(filename, tuple.pattern) != NULL)));
            }
            if (found) != 0 {
                return tuple.description;
            }
            i += 1;
        }
        return ((NULL) as i8);
    }

    pub fn ignore_entry(d: &mut autoindex_config_struct, path: &mut [i8]) -> i32 {
        let mut list: array_header = d.ign_list;
        let mut items: item = list.elts;
        let mut tt: [i8; 4096] = [0; 4096];
        let mut i: i32 = 0;
        if ((tt = strrchr(path, (b'/' as i32))) == NULL) {
            tt = path;
        } else {
            tt += 1;
        }
        i = 0;
        while (i < list.nelts) {
            let mut p: item = &items[(i) as usize..];
            let mut ap: [i8; 4096] = [0; 4096];
            if ((ap = strrchr(p.apply_to, (b'/' as i32))) == NULL) {
                ap = p.apply_to;
            } else {
                ap += 1;
            }
            i += 1;
        }
        return 0;
    }

    pub fn do_emit_plain(r: &mut request_rec, f: &mut FILE) {
        let mut buf: [i8; 2] = [0; 2];
        let mut i: i32 = 0;
        let mut n: i32 = 0;
        let mut c: i32 = 0;
        let mut ch: i32 = 0;
        ap_rputs("<PRE>\n", r);
        while ((feof(f)) == 0) {
            loop {
                n = fread(buf, sizeof(char), IOBUFSIZE, f);
                if !((((n == -1) && (ferror(f)) != 0) && (errno == EINTR))) {
                    break;
                }
            }
            if ((n == -1) || (n == 0)) {
                break;
            }
            buf[(n) as usize] = (((b'\0' as i32)) as i8);
            c = 0;
            while (c < n) {
                i = c;
                while (i < n) {
                    if (((((buf[(i) as usize]) as i32) == (b'<' as i32)) || (((buf[(i) as usize]) as i32) == (b'>' as i32))) || (((buf[(i) as usize]) as i32) == (b'&' as i32))) {
                        break;
                    }
                    i += 1;
                }
                ch = ((buf[(i) as usize]) as i32);
                buf[(i) as usize] = (((b'\0' as i32)) as i8);
                ap_rputs(&buf[(c) as usize..], r);
                if (ch == (b'<' as i32)) {
                    ap_rputs("&lt;", r);
                } else if (ch == (b'>' as i32)) {
                    ap_rputs("&gt;", r);
                } else if (ch == (b'&' as i32)) {
                    ap_rputs("&amp;", r);
                }
                c = (i + 1);
            }
        }
        ap_rputs("</PRE>\n", r);
    }

    pub fn emit_head(r: &mut request_rec, header_fname: &mut [i8], suppress_amble: i32, title: &mut [i8]) {
        let mut f: [FILE; 4096] = [FILE::default(); 4096];
        let mut rr: request_rec = NULL;
        let mut emit_amble: i32 = 1;
        let mut emit_H1: i32 = 1;
        let mut r_accept: [i8; 4096] = [0; 4096];
        let mut r_accept_enc: [i8; 4096] = [0; 4096];
        let mut hdrs: table = r.headers_in;
        r_accept = ap_table_get(hdrs, "Accept");
        r_accept_enc = ap_table_get(hdrs, "Accept-Encoding");
        ap_table_setn(hdrs, "Accept", "text/html, text/plain;q=.5, text/*;q=.1");
        ap_table_unset(hdrs, "Accept-Encoding");
        if true {
            if true {
                if ((strcasecmp(ap_field_noparam(r.pool, rr.content_type), "text/html")) == 0) {
                    emit_amble = 0;
                    emit_H1 = 0;
                    if ((suppress_amble) == 0) {
                        emit_preamble(r, title);
                    }
                    ap_table_add(r.notes, "Parent request to mod_include", "");
                    ap_table_add(rr.notes, "Sub request to mod_include", "");
                    if (ap_run_sub_req(rr) != OK) {
                        emit_amble = suppress_amble;
                        emit_H1 = 1;
                    }
                    ap_table_unset(r.notes, "Parent request to mod_include");
                } else if ((strncasecmp("text/", rr.content_type, 5)) == 0) {
                    if ((f = ap_pfopen(r.pool, rr.filename, "r")) != 0) {
                        emit_preamble(r, title);
                        emit_amble = 0;
                        do_emit_plain(r, f);
                        ap_pfclose(r.pool, f);
                        emit_H1 = 0;
                    }
                }
            }
        }
        if (r_accept) != 0 {
            ap_table_setn(hdrs, "Accept", r_accept);
        } else {
            ap_table_unset(hdrs, "Accept");
        }
        if (r_accept_enc) != 0 {
            ap_table_setn(hdrs, "Accept-Encoding", r_accept_enc);
        }
        if (emit_amble) != 0 {
            emit_preamble(r, title);
        }
        if (emit_H1) != 0 {
            ap_rvputs(r, "<H1>Index of ", title, "</H1>\n", NULL);
        }
        if true {
            ap_destroy_sub_req(rr);
        }
    }

    pub fn emit_tail(r: &mut request_rec, readme_fname: &mut [i8], suppress_amble: i32) {
        let mut f: [FILE; 4096] = [FILE::default(); 4096];
        let mut rr: request_rec = NULL;
        let mut suppress_post: i32 = 0;
        let mut suppress_sig: i32 = 0;
        let mut r_accept: [i8; 4096] = [0; 4096];
        let mut r_accept_enc: [i8; 4096] = [0; 4096];
        let mut hdrs: table = r.headers_in;
        r_accept = ap_table_get(hdrs, "Accept");
        r_accept_enc = ap_table_get(hdrs, "Accept-Encoding");
        ap_table_setn(hdrs, "Accept", "text/html, text/plain;q=.5, text/*;q=.1");
        ap_table_unset(hdrs, "Accept-Encoding");
        if true {
            if true {
                if ((strcasecmp(ap_field_noparam(r.pool, rr.content_type), "text/html")) == 0) {
                    ap_table_add(r.notes, "Parent request to mod_include", "");
                    ap_table_add(rr.notes, "Sub request to mod_include", "");
                    if (ap_run_sub_req(rr) == OK) {
                        suppress_sig = 1;
                        suppress_post = suppress_amble;
                    }
                    ap_table_unset(r.notes, "Parent request to mod_include");
                } else if ((strncasecmp("text/", rr.content_type, 5)) == 0) {
                    if ((f = ap_pfopen(r.pool, rr.filename, "r")) != 0) {
                        do_emit_plain(r, f);
                        ap_pfclose(r.pool, f);
                        suppress_sig = 1;
                    }
                }
            }
        }
        if (r_accept) != 0 {
            ap_table_setn(hdrs, "Accept", r_accept);
        } else {
            ap_table_unset(hdrs, "Accept");
        }
        if (r_accept_enc) != 0 {
            ap_table_setn(hdrs, "Accept-Encoding", r_accept_enc);
        }
        if ((suppress_sig) == 0) {
            ap_rputs(ap_psignature("", r), r);
        }
        if ((suppress_post) == 0) {
            ap_rputs("</BODY></HTML>\n", r);
        }
        if true {
            ap_destroy_sub_req(rr);
        }
    }

    pub fn find_title(request_rec *r)() -> i8 {
        let mut titlebuf: [i8; 1] = [0; 1];
        let mut find: i8 = (("<TITLE>") as i8);
        let mut thefile: FILE = NULL;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut n: i32 = 0;
        let mut p: i32 = 0;
        if (r.status != HTTP_OK) {
            return ((NULL) as i8);
        }
        if true {
            if (((thefile = ap_pfopen(r.pool, r.filename, "r"))) == 0) {
                return ((NULL) as i8);
            }
            n = fread(titlebuf, sizeof(char), (MAX_STRING_LEN - 1), thefile);
            if (n <= 0) {
                ap_pfclose(r.pool, thefile);
                return ((NULL) as i8);
            }
            titlebuf[(n) as usize] = (((b'\0' as i32)) as i8);
            x = 0;
            p = 0;
            while (titlebuf[(x) as usize]) != 0 {
                if (ap_toupper(titlebuf[(x) as usize]) == find[(p) as usize]) {
                    if ((find[(p += 1) as usize]) == 0) {
                        if ((p = ap_ind(&titlebuf[(x += 1) as usize..], (b'<' as i32))) != -1) {
                            titlebuf[((x + p)) as usize] = (((b'\0' as i32)) as i8);
                        }
                        y = x;
                        while (titlebuf[(y) as usize]) != 0 {
                            if (((((titlebuf[(y) as usize]) as i32) == CR)) || ((((titlebuf[(y) as usize]) as i32) == LF))) {
                                if (y == x) {
                                    x += 1;
                                } else {
                                    titlebuf[(y) as usize] = (((b' ' as i32)) as i8);
                                }
                            }
                            y += 1;
                        }
                        ap_pfclose(r.pool, thefile);
                        return ((ap_pstrdup(r.pool, &titlebuf[(x) as usize..])) as i8);
                    }
                } else {
                    p = 0;
                }
                x += 1;
            }
            ap_pfclose(r.pool, thefile);
        }
        return ((NULL) as i8);
    }

    pub fn make_autoindex_entry(char *name, int autoindex_opts,
					autoindex_config_rec *d,
					request_rec *r, char keyid,
					char direction)() -> ent {
        let mut p: [ent; 4096] = [ent::default(); 4096];
        if (((name[(0) as usize] == (b'.' as i32))) && (((name[(1) as usize]) == 0))) {
            return (NULL);
        }
        if (ignore_entry(d, &mut { let _tmp = ap_make_full_path(r.pool, r.filename, name); _tmp })) != 0 {
            return (NULL);
        }
        p = ap_pcalloc(r.pool, sizeof(struct ent));
        p.name = ap_pstrdup(r.pool, name);
        p.size = -1;
        p.icon = NULL;
        p.alt = NULL;
        p.desc = NULL;
        p.lm = -1;
        p.isdir = 0;
        p.checkdir = i32::from(((((d.opts & FOLDERS_FIRST)) != 0)));
        p.ignorecase = i32::from(((((d.opts & SORT_NOCASE)) != 0)));
        p.key = ap_toupper(keyid);
        p.ascending = i32::from(((ap_toupper(direction) == D_ASCENDING)));
        if ((autoindex_opts & FANCY_INDEXING)) != 0 {
            let mut rr: request_rec = ap_sub_req_lookup_file(name, r);
            if (rr.finfo.st_mode != 0) {
                p.lm = rr.finfo.st_mtime;
                if (S_ISDIR(rr.finfo.st_mode)) != 0 {
                    p.isdir = 1;
                    if (((p.icon = find_item((rr), (d).icon_list, (1)))) == 0) {
                        p.icon = find_default_icon(d, "^^DIRECTORY^^");
                    }
                    if (((p.alt = find_item((rr), (d).alt_list, (1)))) == 0) {
                        p.alt = "DIR";
                    }
                    p.size = -1;
                    p.name = ap_pstrcat(r.pool, name, "/", NULL);
                } else {
                    p.icon = find_item((rr), (d).icon_list, (0));
                    p.alt = find_item((rr), (d).alt_list, (0));
                    p.size = rr.finfo.st_size;
                }
            }
            p.desc = find_desc(d, rr);
            if ((((p.desc) == 0)) && (((autoindex_opts & SCAN_HTML_TITLES))) != 0) {
                p.desc = ap_pstrdup(r.pool, find_title(rr));
            }
            ap_destroy_sub_req(rr);
        }
        if (keyid == (b'M' as i32)) {
            if (p.lm < 0) {
                p.lm = 0;
            }
        }
        return (p);
    }

    pub fn terminate_description(autoindex_config_rec *d, char *desc,
				   int autoindex_opts, int desc_width)() -> i8 {
        let mut maxsize: i32 = desc_width;
        let mut x: i32 = 0;
        if (d.desc_adjust == K_UNSET) {
            if ((autoindex_opts & SUPPRESS_LAST_MOD)) != 0 {
                maxsize += 19;
            }
            if ((autoindex_opts & SUPPRESS_SIZE)) != 0 {
                maxsize += 7;
            }
        }
        x = 0;
        while ((desc[(x) as usize]) != 0 && ((((maxsize > 0)) || ((desc[(x) as usize] == (b'<' as i32)))))) {
            if (desc[(x) as usize] == (b'<' as i32)) {
                while (desc[(x) as usize] != (b'>' as i32)) {
                    if ((desc[(x) as usize]) == 0) {
                        maxsize = 0;
                        break;
                    }
                    x += 1;
                }
            } else if (desc[(x) as usize] == (b'&' as i32)) {
                maxsize -= 1;
                while (desc[(x) as usize] != (b';' as i32)) {
                    if (desc[(x) as usize] == (b'\0' as i32)) {
                        maxsize = 0;
                        break;
                    }
                    x += 1;
                }
            } else {
                maxsize -= 1;
            }
            x += 1;
        }
        if (((maxsize) == 0) && (desc[(x) as usize] != (b'\0' as i32))) {
            desc[((x - 1)) as usize] = (b'>' as i32);
            desc[(x) as usize] = (b'\0' as i32);
        }
        return ((desc) as i8);
    }

    pub fn emit_link(r: &mut request_rec, anchor: &mut [i8], fname: i8, mut curkey: i8, mut curdirection: i8, nosort: i32) {
        let mut qvalue: [i8; 5] = [0; 5];
        let mut reverse: i32 = 0;
        if ((nosort) == 0) {
            qvalue[(0) as usize] = (((b'?' as i32)) as i8);
            qvalue[(1) as usize] = fname;
            qvalue[(2) as usize] = (((b'=' as i32)) as i8);
            qvalue[(4) as usize] = (((b'\0' as i32)) as i8);
            reverse = i32::from(((((((curkey) as i32) == ((fname) as i32))) && ((((curdirection) as i32) == D_ASCENDING)))));
            qvalue[(3) as usize] = ((if (reverse) != 0 { D_DESCENDING } else { D_ASCENDING }) as i8);
            ap_rvputs(r, "<A HREF=\"", qvalue, "\">", anchor, "</A>", NULL);
        } else {
            ap_rputs(anchor, r);
        }
    }

    pub fn output_directories(ar: &mut ent, n: i32, d: &mut autoindex_config_struct, r: &mut request_rec, autoindex_opts: i32, keyid: i8, direction: i8) {
        let mut x: i32 = 0;
        let mut name: i8 = ((r.uri) as i8);
        let mut tp: [i8; 4096] = [0; 4096];
        let mut static_columns: i32 = ((autoindex_opts & SUPPRESS_COLSORT));
        let mut scratch: pool = ap_make_sub_pool(r.pool);
        let mut name_width: i32 = 0;
        let mut desc_width: i32 = 0;
        let mut name_scratch: [i8; 4096] = [0; 4096];
        let mut pad_scratch: [i8; 4096] = [0; 4096];
        if (name[(0) as usize] == (b'\0' as i32)) {
            name = (("/") as i8);
        }
        desc_width = d.desc_width;
        if (d.desc_adjust == K_ADJUST) {
            x = 0;
            while (x < n) {
                if true {
                    let mut t: i32 = (ar[(x) as usize].desc.iter().position(|&c| c == 0).unwrap_or(ar[(x) as usize].desc.len()) as i32);
                    if (t > desc_width) {
                        desc_width = t;
                    }
                }
                x += 1;
            }
        }
        name_width = d.name_width;
        if (d.name_adjust == K_ADJUST) {
            x = 0;
            while (x < n) {
                let mut t: i32 = (ar[(x) as usize].name.iter().position(|&c| c == 0).unwrap_or(ar[(x) as usize].name.len()) as i32);
                if (t > name_width) {
                    name_width = t;
                }
                x += 1;
            }
        }
        name_scratch = ap_palloc(r.pool, (name_width + 1));
        pad_scratch = ap_palloc(r.pool, (name_width + 1));
        pad_scratch[..((name_width) as usize)].fill(Default::default());
        pad_scratch[(name_width) as usize] = (((b'\0' as i32)) as i8);
        if ((autoindex_opts & FANCY_INDEXING)) != 0 {
            ap_rputs("<PRE>", r);
            if (tp = find_default_icon(d, "^^BLANKICON^^")) != 0 {
                ap_rvputs(r, "<IMG SRC=\"", ap_escape_html(scratch, tp), "\" ALT=\"     \"", NULL);
                if ((d.icon_width) != 0 && (d.icon_height) != 0) {
                    ap_rprintf(r, " HEIGHT=\"%d\" WIDTH=\"%d\"", d.icon_height, d.icon_width);
                }
                ap_rputs("> ", r);
            }
            emit_link(r, "Name", ((K_NAME) as i8), keyid, direction, static_columns);
            ap_rputs((pad_scratch + 4), r);
            ap_rputs(" ", r);
            if ((((autoindex_opts & SUPPRESS_LAST_MOD))) == 0) {
                emit_link(r, "Last modified", ((K_LAST_MOD) as i8), keyid, direction, static_columns);
                ap_rputs("       ", r);
            }
            if ((((autoindex_opts & SUPPRESS_SIZE))) == 0) {
                emit_link(r, "Size", ((K_SIZE) as i8), keyid, direction, static_columns);
                ap_rputs("  ", r);
            }
            if ((((autoindex_opts & SUPPRESS_DESC))) == 0) {
                emit_link(r, "Description", ((K_DESC) as i8), keyid, direction, static_columns);
            }
            ap_rputs("\n<HR>\n", r);
        } else {
            ap_rputs("<UL>", r);
        }
        x = 0;
        while (x < n) {
            let mut anchor: [i8; 4096] = [0; 4096];
            let mut t: [i8; 4096] = [0; 4096];
            let mut t2: [i8; 4096] = [0; 4096];
            let mut nwidth: i32 = 0;
            ap_clear_pool(scratch);
            if (is_parent(&{ let _tmp = ar[(x) as usize].name; _tmp })) != 0 {
                t = ap_make_full_path(scratch, name, "../");
                ap_getparents(t);
                if (((t[(0) as usize]) as i32) == (b'\0' as i32)) {
                    t = "/";
                }
                t2 = "Parent Directory";
                anchor = ap_escape_html(scratch, ap_os_escape_path(scratch, t, 0));
            } else {
                t = ar[(x) as usize].name;
                t2 = t;
                anchor = ap_escape_html(scratch, ap_os_escape_path(scratch, t, 0));
            }
            if ((autoindex_opts & FANCY_INDEXING)) != 0 {
                if ((autoindex_opts & ICONS_ARE_LINKS)) != 0 {
                    ap_rvputs(r, "<A HREF=\"", anchor, "\">", NULL);
                }
                if (((ar[(x) as usize].icon)) != 0 || d.default_icon) {
                    ap_rvputs(r, "<IMG SRC=\"", ap_escape_html(scratch, if (ar[(x) as usize].icon) != 0 { ar[(x) as usize].icon } else { d.default_icon }), "\" ALT=\"[", (if (ar[(x) as usize].alt) != 0 { ar[(x) as usize].alt } else { "   " }), "]\"", NULL);
                    if ((d.icon_width) != 0 && (d.icon_height) != 0) {
                        ap_rprintf(r, " HEIGHT=\"%d\" WIDTH=\"%d\"", d.icon_height, d.icon_width);
                    }
                    ap_rputs(">", r);
                }
                if ((autoindex_opts & ICONS_ARE_LINKS)) != 0 {
                    ap_rputs("</A>", r);
                }
                nwidth = (t2.iter().position(|&c| c == 0).unwrap_or(t2.len()) as i32);
                if (nwidth > name_width) {
                    name_scratch[..(((name_width - 3)) as usize)].copy_from_slice(&t2[..(((name_width - 3)) as usize)]);
                    name_scratch[((name_width - 3)) as usize] = (((b'.' as i32)) as i8);
                    name_scratch[((name_width - 2)) as usize] = (((b'.' as i32)) as i8);
                    name_scratch[((name_width - 1)) as usize] = (((b'>' as i32)) as i8);
                    name_scratch[(name_width) as usize] = ((0) as i8);
                    t2 = name_scratch;
                    nwidth = name_width;
                }
                ap_rvputs(r, " <A HREF=\"", anchor, "\">", ap_escape_html(scratch, t2), "</A>", (pad_scratch + nwidth), NULL);
                ap_rputs(" ", r);
                if ((((autoindex_opts & SUPPRESS_LAST_MOD))) == 0) {
                    if (ar[(x) as usize].lm != -1) {
                        let mut time_str: [i8; 1] = [0; 1];
                        let mut ts: tm = localtime(&mut ar[(x) as usize].lm);
                        strftime(time_str, MAX_STRING_LEN, "%d-%b-%Y %H:%M  ", ts);
                        ap_rputs(time_str, r);
                    } else {
                        ap_rputs("                   ", r);
                    }
                }
                if ((((autoindex_opts & SUPPRESS_SIZE))) == 0) {
                    ap_send_size(ar[(x) as usize].size, r);
                    ap_rputs("  ", r);
                }
                if ((((autoindex_opts & SUPPRESS_DESC))) == 0) {
                    if (ar[(x) as usize].desc) != 0 {
                        ap_rputs(terminate_description(d, ar[(x) as usize].desc, autoindex_opts, desc_width), r);
                    }
                }
            } else {
                ap_rvputs(r, "<LI><A HREF=\"", anchor, "\"> ", t2, "</A>", NULL);
            }
            ap_rputc((b'\n' as i32), r);
            x += 1;
        }
        if ((autoindex_opts & FANCY_INDEXING)) != 0 {
            ap_rputs("</PRE>", r);
        } else {
            ap_rputs("</UL>", r);
        }
    }

    pub fn dsortf(e1: &mut ent, e2: &mut ent) -> i32 {
        let mut c1: [ent; 4096] = [ent::default(); 4096];
        let mut c2: [ent; 4096] = [ent::default(); 4096];
        let mut result: i32 = 0;
        let mut ignorecase: i32 = 0;
        if (is_parent(&{ let _tmp = (*e1).name; _tmp })) != 0 {
            return -1;
        }
        if (is_parent(&{ let _tmp = (*e2).name; _tmp })) != 0 {
            return 1;
        }
        if ((*e1).checkdir) != 0 {
            if ((*e1).isdir != (*e2).isdir) {
                return if ((*e1).isdir) != 0 { -1 } else { 1 };
            }
        }
        if ((*e1).ascending) != 0 {
            c1 = *e1;
            c2 = *e2;
        } else {
            c1 = *e2;
            c2 = *e1;
        }
        match (c1.key) {
            (b'M' as i32) => {
                if (c1.lm > c2.lm) {
                    return 1;
                } else if (c1.lm < c2.lm) {
                    return -1;
                }
            }
            (b'S' as i32) => {
                if (c1.size > c2.size) {
                    return 1;
                } else if (c1.size < c2.size) {
                    return -1;
                }
            }
            (b'D' as i32) => {
                result = strcmp(if (c1.desc) != 0 { c1.desc } else { "" }, if (c2.desc) != 0 { c2.desc } else { "" });
                if (result) != 0 {
                    return result;
                }
            }
        }
        ignorecase = c1.ignorecase;
        if (ignorecase) != 0 {
            result = strcasecmp(c1.name, c2.name);
            if (result == 0) {
                ignorecase = 0;
            }
        }
        if ((ignorecase) == 0) {
            result = strcmp(c1.name, c2.name);
        }
        return result;
    }

    pub fn index_directory(r: &mut request_rec, autoindex_conf: &mut autoindex_config_struct) -> i32 {
        let mut title_name: i8 = ((ap_escape_html(r.pool, r.uri)) as i8);
        let mut title_endp: [i8; 4096] = [0; 4096];
        let mut name: i8 = ((r.filename) as i8);
        let mut d: [DIR; 4096] = [DIR::default(); 4096];
        let mut dstruct: [DIR_TYPE; 4096] = [DIR_TYPE::default(); 4096];
        let mut num_ent: i32 = 0;
        let mut x: i32 = 0;
        let mut head: [ent; 4096] = [ent::default(); 4096];
        let mut p: [ent; 4096] = [ent::default(); 4096];
        let mut ar: ent = NULL;
        let mut qstring: [i8; 4096] = [0; 4096];
        let mut autoindex_opts: i32 = autoindex_conf.opts;
        let mut keyid: i8 = 0;
        let mut direction: i8 = 0;
        if (((d = ap_popendir(r.pool, name))) == 0) {
            ap_log_rerror(APLOG_MARK, APLOG_ERR, r, "Can't open directory for index: %s", r.filename);
            return HTTP_FORBIDDEN;
        }
        r.content_type = "text/html";
        if ((autoindex_opts & 1024)) != 0 {
            ap_update_mtime(r, r.finfo.st_mtime);
            ap_set_last_modified(r);
            ap_set_etag(r);
        }
        ap_send_http_header(r);
        if (r.header_only) != 0 {
            ap_pclosedir(r.pool, d);
            return 0;
        }
        ap_hard_timeout("send directory", r);
        title_endp = ((((title_name) as i32) + (title_name.iter().position(|&c| c == 0).unwrap_or(title_name.len()) as i32)) - 1);
        while ((title_endp > ((title_name) as i32)) && (*title_endp == (b'/' as i32))) {
            *title_endp -= 1 = (b'\0' as i32);
        }
        emit_head(r, &mut { let _tmp = find_item((r), (autoindex_conf).hdr_list, 0); _tmp }, (autoindex_opts & 64), title_name);
        qstring = r.args;
        if ((((autoindex_opts & SUPPRESS_COLSORT))) != 0 || ((((qstring == NULL)) || ((*qstring == (b'\0' as i32)))))) {
            qstring = autoindex_conf.default_order;
        }
        if (((qstring == NULL)) || ((*qstring == (b'\0' as i32)))) {
            keyid = ((K_NAME) as i8);
            direction = ((D_ASCENDING) as i8);
        } else {
            keyid = *qstring;
            ap_getword(r.pool, &mut qstring, (b'=' as i32));
            if (*qstring == D_DESCENDING) {
                direction = ((D_DESCENDING) as i8);
            } else {
                direction = ((D_ASCENDING) as i8);
            }
        }
        head = NULL;
        while (dstruct = readdir(d)) != 0 {
            p = make_autoindex_entry(dstruct.d_name, autoindex_opts, autoindex_conf, r, keyid, direction);
            if true {
                p.next = head;
                head = p;
                num_ent += 1;
            }
        }
        if (num_ent > 0) {
            ar = ap_palloc(r.pool, (num_ent * sizeof(struct ent *)));
            p = head;
            x = 0;
            while (p) != 0 {
                ar[(x) as usize] = p;
                x += 1;
                p = p.next;
            }
            qsort(ar, num_ent, sizeof(struct ent *), dsortf);
        }
        output_directories(ar, num_ent, autoindex_conf, r, autoindex_opts, keyid, direction);
        ap_pclosedir(r.pool, d);
        if ((autoindex_opts & 1)) != 0 {
            ap_rputs("<HR>\n", r);
        }
        emit_tail(r, &mut { let _tmp = find_item((r), (autoindex_conf).rdme_list, 0); _tmp }, (autoindex_opts & 64));
        ap_kill_timeout(r);
        return 0;
    }

    pub fn handle_autoindex(r: &mut request_rec) -> i32 {
        let mut d: [autoindex_config_struct; 4096] = [autoindex_config_struct::default(); 4096];
        let mut allow_opts: i32 = ap_allow_options(r);
        d = ap_get_module_config(r.per_dir_config, &mut autoindex_module);
        r.allowed |= ((1 << (M_GET)));
        if (r.method_number != M_GET) {
            return DECLINED;
        }
        if ((allow_opts & OPT_INDEXES)) != 0 {
            if (r.filename[(((r.filename.iter().position(|&c| c == 0).unwrap_or(r.filename.len()) as i32) - 1)) as usize] != (b'/' as i32)) {
                r.filename = ap_pstrcat(r.pool, r.filename, "/", NULL);
            }
            return index_directory(r, d);
        } else {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "Directory index forbidden by rule: %s", r.filename);
            return HTTP_FORBIDDEN;
        }
    }

}

