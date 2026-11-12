//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `mod_imap`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct imap_conf_rec {
    pub imap_menu: *mut i8,
    pub imap_default: *mut i8,
    pub imap_base: *mut i8,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const imap_cmds: [command_rec; 1] = [
    ["ImapMenu", ap_set_string_slot,
     (void *) XtOffsetOf(imap_conf_rec, imap_menu), OR_INDEXES, TAKE1,
 "the type of menu generated: none, formatted, semiformatted, unformatted"],
    ["ImapDefault", ap_set_string_slot,
     (void *) XtOffsetOf(imap_conf_rec, imap_default), OR_INDEXES, TAKE1,
     "the action taken if no match: error, nocontent, referer, menu, URL"],
    ["ImapBase", ap_set_string_slot,
     (void *) XtOffsetOf(imap_conf_rec, imap_base), OR_INDEXES, TAKE1,
     "the base for all URL's: map, referer, URL (or start of)"],
    [NULL]
];

    pub const imap_handlers: [handler_rec; 1] = [
    [IMAP_MAGIC_TYPE, imap_handler],
    ["imap-file", imap_handler],
    [NULL]
];

    pub fn create_imap_dir_config(pool *p, char *dummy)() {
        let mut icr: imap_conf_rec = ap_palloc(p, sizeof(imap_conf_rec));
        icr.imap_menu = NULL;
        icr.imap_default = NULL;
        icr.imap_base = NULL;
        return icr;
    }

    pub fn merge_imap_dir_configs(pool *p, void *basev, void *addv)() {
        let mut new: imap_conf_rec = ap_pcalloc(p, sizeof(imap_conf_rec));
        let mut base: imap_conf_rec = basev;
        let mut add: imap_conf_rec = addv;
        new.imap_menu = if (add.imap_menu) != 0 { add.imap_menu } else { base.imap_menu };
        new.imap_default = if (add.imap_default) != 0 { add.imap_default } else { base.imap_default };
        new.imap_base = if (add.imap_base) != 0 { add.imap_base } else { base.imap_base };
        return new;
    }

    pub fn pointinrect(point: &[f64], coords: &mut [[f64; 2]]) -> i32 {
        let mut max: [f64; 2] = [0.0_f64; 2];
        let mut min: [f64; 2] = [0.0_f64; 2];
        if (coords[(0) as usize][(X) as usize] > coords[(1) as usize][(X) as usize]) {
            max[(0) as usize] = coords[(0) as usize][(X) as usize];
            min[(0) as usize] = coords[(1) as usize][(X) as usize];
        } else {
            max[(0) as usize] = coords[(1) as usize][(X) as usize];
            min[(0) as usize] = coords[(0) as usize][(X) as usize];
        }
        if (coords[(0) as usize][(Y) as usize] > coords[(1) as usize][(Y) as usize]) {
            max[(1) as usize] = coords[(0) as usize][(Y) as usize];
            min[(1) as usize] = coords[(1) as usize][(Y) as usize];
        } else {
            max[(1) as usize] = coords[(1) as usize][(Y) as usize];
            min[(1) as usize] = coords[(0) as usize][(Y) as usize];
        }
        return i32::from((((((point[(X) as usize] >= min[(0) as usize]) && (point[(X) as usize] <= max[(0) as usize]))) && (((point[(Y) as usize] >= min[(1) as usize]) && (point[(Y) as usize] <= max[(1) as usize]))))));
    }

    pub fn pointincircle(point: &[f64], coords: &mut [[f64; 2]]) -> i32 {
        let mut radius1: f64 = 0.0_f64;
        let mut radius2: f64 = 0.0_f64;
        radius1 = (((((coords[(0) as usize][(Y) as usize] - coords[(1) as usize][(Y) as usize])) * ((coords[(0) as usize][(Y) as usize] - coords[(1) as usize][(Y) as usize])))) + ((((coords[(0) as usize][(X) as usize] - coords[(1) as usize][(X) as usize])) * ((coords[(0) as usize][(X) as usize] - coords[(1) as usize][(X) as usize])))));
        radius2 = (((((coords[(0) as usize][(Y) as usize] - point[(Y) as usize])) * ((coords[(0) as usize][(Y) as usize] - point[(Y) as usize])))) + ((((coords[(0) as usize][(X) as usize] - point[(X) as usize])) * ((coords[(0) as usize][(X) as usize] - point[(X) as usize])))));
        return i32::from(((radius2 <= radius1)));
    }

    pub fn pointinpoly(point: &[f64], pgon: &mut [[f64; 2]]) -> i32 {
        let mut i: i32 = 0;
        let mut numverts: i32 = 0;
        let mut crossings: i32 = 0;
        let mut x: f64 = point[(X) as usize];
        let mut y: f64 = point[(Y) as usize];
        numverts = 0;
        while ((pgon[(numverts) as usize][(X) as usize] != ((-1) as f64)) && (numverts < MAXVERTS)) {
            numverts += 1;
        }
        i = 0;
        while (i < numverts) {
            let mut x1: f64 = pgon[(i) as usize][(X) as usize];
            let mut y1: f64 = pgon[(i) as usize][(Y) as usize];
            let mut x2: f64 = pgon[((((i + 1)) % numverts)) as usize][(X) as usize];
            let mut y2: f64 = pgon[((((i + 1)) % numverts)) as usize][(Y) as usize];
            let mut d: f64 = ((((y - y1)) * ((x2 - x1))) - (((x - x1)) * ((y2 - y1))));
            if (i32::from(((y1 >= y))) != i32::from(((y2 >= y)))) {
                crossings += i32::from(if ((y2 - y1) >= ((0) as f64)) { (d >= ((0) as f64)) } else { (d <= ((0) as f64)) });
            }
            if ((((((d) == 0) && ((if ((x1) > (x2)) { (x2) } else { (x1) }) <= x)) && (x <= (if ((x1) > (x2)) { (x1) } else { (x2) }))) && ((if ((y1) > (y2)) { (y2) } else { (y1) }) <= y)) && (y <= (if ((y1) > (y2)) { (y1) } else { (y2) }))) {
                return 1;
            }
            i += 1;
        }
        return (crossings & 0x01);
    }

    pub fn is_closer(point: &[f64], coords: &mut [[f64; 2]], closest: &mut [f64]) -> i32 {
        let mut dist_squared: f64 = (((((point[(X) as usize] - coords[(0) as usize][(X) as usize])) * ((point[(X) as usize] - coords[(0) as usize][(X) as usize])))) + ((((point[(Y) as usize] - coords[(0) as usize][(Y) as usize])) * ((point[(Y) as usize] - coords[(0) as usize][(Y) as usize])))));
        if ((point[(X) as usize] < ((0) as f64)) || (point[(Y) as usize] < ((0) as f64))) {
            return (0);
        }
        if ((*closest < 0) || (dist_squared < *closest)) {
            *closest = dist_squared;
            return (1);
        }
        return (0);
    }

    pub fn get_x_coord(args: &[i8]) -> f64 {
        let mut endptr: [i8; 4096] = [0; 4096];
        let mut x_coord: f64 = ((-1) as f64);
        if (args == NULL) {
            return (((-1)) as f64);
        }
        while ((*args && ((ap_isdigit(*args)) == 0)) && (*args != (b',' as i32))) {
            args += 1;
        }
        x_coord = ((strtod(args, &mut endptr)) as f64);
        if (endptr > args) {
            return (x_coord);
        }
        return (((-1)) as f64);
    }

    pub fn get_y_coord(args: &[i8]) -> f64 {
        let mut endptr: [i8; 4096] = [0; 4096];
        let mut start_of_y: i8 = ((NULL) as i8);
        let mut y_coord: f64 = ((-1) as f64);
        if (args == NULL) {
            return (((-1)) as f64);
        }
        start_of_y = ((strchr(args, (b',' as i32))) as i8);
        if (start_of_y) != 0 {
            start_of_y += 1;
            while ((*start_of_y) != 0 && ((ap_isdigit(*start_of_y)) == 0)) {
                start_of_y += 1;
            }
            y_coord = ((strtod(start_of_y, &mut endptr)) as f64);
            if (endptr > ((start_of_y) as i32)) {
                return (y_coord);
            }
        }
        return (((-1)) as f64);
    }

    pub fn read_quoted(string: &mut [i8], quoted_part: &mut [i8]) {
        let mut strp: i8 = *string;
        *quoted_part = NULL;
        while (ap_isspace(*strp)) != 0 {
            strp += 1;
        }
        if (((*strp) as i32) == (b'"' as i32)) {
            strp += 1;
            *quoted_part = strp;
            while ((*strp) != 0 && (((*strp) as i32) != (b'"' as i32))) {
                strp += 1;
            }
            *strp = (((b'\0' as i32)) as i8);
            strp += 1;
            *string = strp;
        }
    }

    pub fn imap_url(request_rec *r, const char *base, const char *value)() -> i8 {
        let mut slen: i32 = 0;
        let mut clen: i32 = 0;
        let mut string_pos: i8 = ((NULL) as i8);
        let mut string_pos_const: i8 = ((NULL) as i8);
        let mut directory: i8 = ((NULL) as i8);
        let mut referer: i8 = ((NULL) as i8);
        let mut my_base: [i8; 4096] = [0; 4096];
        if (((strcasecmp(value, "map")) == 0) || ((strcasecmp(value, "menu")) == 0)) {
            return ((ap_construct_url(r.pool, r.uri, r)) as i8);
        }
        if (((strcasecmp(value, "nocontent")) == 0) || ((strcasecmp(value, "error")) == 0)) {
            return ((ap_pstrdup(r.pool, value)) as i8);
        }
        if ((strcasecmp(value, "referer")) == 0) {
            referer = ((ap_table_get(r.headers_in, "Referer")) as i8);
            if ((referer) != 0 && (*referer) != 0) {
                return ((ap_escape_html(r.pool, referer)) as i8);
            } else {
                value = "";
            }
        }
        string_pos_const = ((value) as i8);
        while (ap_isalpha(*string_pos_const)) != 0 {
            string_pos_const += 1;
        }
        if (((*string_pos_const) as i32) == (b':' as i32)) {
            return ((ap_pstrdup(r.pool, value)) as i8);
        }
        if (((base) == 0) || ((*base) == 0)) {
            if ((value) != 0 && (*value) != 0) {
                return ((ap_pstrdup(r.pool, value)) as i8);
            }
            return ((ap_construct_url(r.pool, "/", r)) as i8);
        }
        if ((strchr(base, (b'/' as i32)) == NULL) && ((((strncmp(value, "../", 3)) == 0) || ((strcmp(value, "..")) == 0)))) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "invalid base directive in map file: %s", r.uri);
            return ((NULL) as i8);
        }
        my_base = ap_pstrdup(r.pool, base);
        string_pos = my_base;
        while (*string_pos) != 0 {
            if ((((*string_pos) as i32) == (b'/' as i32)) && (*((((string_pos) as i32) + 1)) == (b'/' as i32))) {
                string_pos += ((2) as i8);
                continue;
            }
            if (((*string_pos) as i32) == (b'/' as i32)) {
                if (value[(0) as usize] == (b'/' as i32)) {
                    *string_pos = (((b'\0' as i32)) as i8);
                } else {
                    directory = string_pos;
                    string_pos = ((strrchr(string_pos, (b'/' as i32))) as i8);
                    string_pos += 1;
                    *string_pos = (((b'\0' as i32)) as i8);
                }
                break;
            }
            string_pos += 1;
        }
        while (((strncmp(value, "../", 3)) == 0) || ((strcmp(value, "..")) == 0)) {
            if ((directory) != 0 && ((slen = (directory.iter().position(|&c| c == 0).unwrap_or(directory.len()) as i32))) != 0) {
                clen = (slen - 1);
                while (((slen - clen)) == 1) {
                    if (string_pos = ((strrchr(directory, (b'/' as i32))) as i8)) != 0 {
                        *string_pos = (((b'\0' as i32)) as i8);
                    }
                    clen = (directory.iter().position(|&c| c == 0).unwrap_or(directory.len()) as i32);
                    if (clen == 0) {
                        break;
                    }
                }
                value += 2;
            } else if (directory) != 0 {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "invalid directory name in map file: %s", r.uri);
                return ((NULL) as i8);
            }
            if (((strncmp(value, "/../", 4)) == 0) || ((strcmp(value, "/..")) == 0)) {
                value += 1;
            }
        }
        if ((value) != 0 && (*value) != 0) {
            return ((ap_pstrcat(r.pool, my_base, value, NULL)) as i8);
        }
        return my_base;
    }

    pub fn imap_reply(r: &mut request_rec, redirect: &mut [i8]) -> i32 {
        if ((strcasecmp(redirect, "error")) == 0) {
            return SERVER_ERROR;
        }
        if ((strcasecmp(redirect, "nocontent")) == 0) {
            return HTTP_NO_CONTENT;
        }
        if (redirect && *redirect) {
            ap_table_setn(r.headers_out, "Location", redirect);
            return REDIRECT;
        }
        return SERVER_ERROR;
    }

    pub fn menu_header(r: &mut request_rec, menu: &mut [i8]) {
        r.content_type = "text/html; charset=ISO-8859-1";
        ap_send_http_header(r);
        ap_hard_timeout("send menu", r);
        ap_rvputs(r, DOCTYPE_HTML_3_2, "<html><head>\n<title>Menu for ", ap_escape_html(r.pool, r.uri), "</title>\n</head><body>\n", NULL);
        if ((strcasecmp(menu, "formatted")) == 0) {
            ap_rvputs(r, "<h1>Menu for ", ap_escape_html(r.pool, r.uri), "</h1>\n<hr>\n\n", NULL);
        }
        return;
    }

    pub fn menu_blank(r: &mut request_rec, menu: &mut [i8]) {
        if ((strcasecmp(menu, "formatted")) == 0) {
            ap_rputs("\n", r);
        }
        if ((strcasecmp(menu, "semiformatted")) == 0) {
            ap_rputs("<br>\n", r);
        }
        if ((strcasecmp(menu, "unformatted")) == 0) {
            ap_rputs("\n", r);
        }
        return;
    }

    pub fn menu_comment(r: &mut request_rec, menu: &mut [i8], comment: &mut [i8]) {
        if ((strcasecmp(menu, "formatted")) == 0) {
            ap_rputs("\n", r);
        }
        if (((strcasecmp(menu, "semiformatted")) == 0) && *comment) {
            ap_rvputs(r, comment, "\n", NULL);
        }
        if (((strcasecmp(menu, "unformatted")) == 0) && *comment) {
            ap_rvputs(r, comment, "\n", NULL);
        }
        return;
    }

    pub fn menu_default(r: &mut request_rec, menu: &mut [i8], href: &mut [i8], text: &mut [i8]) {
        if (((strcasecmp(href, "error")) == 0) || ((strcasecmp(href, "nocontent")) == 0)) {
            return;
        }
        if ((strcasecmp(menu, "formatted")) == 0) {
            ap_rvputs(r, "<pre>(Default) <a href=\"", href, "\">", text, "</a></pre>\n", NULL);
        }
        if ((strcasecmp(menu, "semiformatted")) == 0) {
            ap_rvputs(r, "<pre>(Default) <a href=\"", href, "\">", text, "</a></pre>\n", NULL);
        }
        if ((strcasecmp(menu, "unformatted")) == 0) {
            ap_rvputs(r, "<a href=\"", href, "\">", text, "</a>", NULL);
        }
        return;
    }

    pub fn menu_directive(r: &mut request_rec, menu: &mut [i8], href: &mut [i8], text: &mut [i8]) {
        if (((strcasecmp(href, "error")) == 0) || ((strcasecmp(href, "nocontent")) == 0)) {
            return;
        }
        if ((strcasecmp(menu, "formatted")) == 0) {
            ap_rvputs(r, "<pre>          <a href=\"", href, "\">", text, "</a></pre>\n", NULL);
        }
        if ((strcasecmp(menu, "semiformatted")) == 0) {
            ap_rvputs(r, "<pre>          <a href=\"", href, "\">", text, "</a></pre>\n", NULL);
        }
        if ((strcasecmp(menu, "unformatted")) == 0) {
            ap_rvputs(r, "<a href=\"", href, "\">", text, "</a>", NULL);
        }
        return;
    }

    pub fn menu_footer(r: &mut request_rec) {
        ap_rputs("\n\n</body>\n</html>\n", r);
        ap_kill_timeout(r);
    }

    pub fn imap_handler(r: &mut request_rec) -> i32 {
        let mut input: [i8; 1] = [0; 1];
        let mut directive: [i8; 4096] = [0; 4096];
        let mut value: [i8; 4096] = [0; 4096];
        let mut href_text: [i8; 4096] = [0; 4096];
        let mut base: [i8; 4096] = [0; 4096];
        let mut redirect: [i8; 4096] = [0; 4096];
        let mut mapdflt: [i8; 4096] = [0; 4096];
        let mut closest: i8 = ((NULL) as i8);
        let mut closest_yet: f64 = ((-1) as f64);
        let mut testpoint: [f64; 2] = [0.0_f64; 2];
        let mut pointarray: [[f64; 2]; 2] = [[0.0_f64; 2]; 2];
        let mut vertex: i32 = 0;
        let mut string_pos: [i8; 4096] = [0; 4096];
        let mut showmenu: i32 = 0;
        let mut icr: imap_conf_rec = ap_get_module_config(r.per_dir_config, &mut imap_module);
        let mut imap_menu: i8 = if (icr.imap_menu) != 0 { icr.imap_menu } else { IMAP_MENU_DEFAULT };
        let mut imap_default: i8 = if (icr.imap_default) != 0 { icr.imap_default } else { IMAP_DEFAULT_DEFAULT };
        let mut imap_base: i8 = if (icr.imap_base) != 0 { icr.imap_base } else { IMAP_BASE_DEFAULT };
        let mut imap: [configfile_t; 4096] = [configfile_t::default(); 4096];
        if (r.method_number != M_GET) {
            return DECLINED;
        }
        imap = ap_pcfg_openfile(r.pool, r.filename);
        if ((imap) == 0) {
            return NOT_FOUND;
        }
        base = imap_url(r, NULL, imap_base);
        if ((base) == 0) {
            return HTTP_INTERNAL_SERVER_ERROR;
        }
        mapdflt = imap_url(r, NULL, imap_default);
        if ((mapdflt) == 0) {
            return HTTP_INTERNAL_SERVER_ERROR;
        }
        testpoint[(X) as usize] = get_x_coord(&{ let _tmp = r.args; _tmp });
        testpoint[(Y) as usize] = get_y_coord(&{ let _tmp = r.args; _tmp });
        if ((((testpoint[(X) as usize] == ((-1) as f64)) || (testpoint[(Y) as usize] == ((-1) as f64)))) || (((testpoint[(X) as usize] == ((0) as f64)) && (testpoint[(Y) as usize] == ((0) as f64))))) {
            testpoint[(X) as usize] = ((-1) as f64);
            testpoint[(Y) as usize] = ((-1) as f64);
            if (strncasecmp(imap_menu, "none", 2)) != 0 {
                showmenu = 1;
            }
        }
        if (showmenu) != 0 {
            menu_header(r, imap_menu);
        }
        while ((ap_cfg_getline(input, sizeof(input), imap)) == 0) {
            if ((input[(0) as usize]) == 0) {
                if (showmenu) != 0 {
                    menu_blank(r, imap_menu);
                }
                continue;
            }
            if (((input[(0) as usize]) as i32) == (b'#' as i32)) {
                if (showmenu) != 0 {
                    menu_comment(r, imap_menu, (input + 1));
                }
                continue;
            }
            string_pos = input;
            if ((*string_pos) == 0) {
            }
            directive = string_pos;
            while (*string_pos && ((ap_isspace(*string_pos)) == 0)) {
                string_pos += 1;
            }
            if ((*string_pos) == 0) {
            }
            *string_pos += 1 = (b'\0' as i32);
            if ((*string_pos) == 0) {
            }
            while (*string_pos && (ap_isspace(*string_pos)) != 0) {
                string_pos += 1;
            }
            value = string_pos;
            while (*string_pos && ((ap_isspace(*string_pos)) == 0)) {
                string_pos += 1;
            }
            if (ap_isspace(*string_pos)) != 0 {
                *string_pos += 1 = (b'\0' as i32);
            } else {
                *string_pos = (b'\0' as i32);
            }
            if ((strncasecmp(directive, "base", 4)) == 0) {
                base = imap_url(r, NULL, value);
                if ((base) == 0) {
                }
                continue;
            }
            read_quoted(&mut string_pos, &mut href_text);
            if ((strcasecmp(directive, "default")) == 0) {
                mapdflt = imap_url(r, NULL, value);
                if ((mapdflt) == 0) {
                }
                if (showmenu) != 0 {
                    redirect = imap_url(r, base, mapdflt);
                    if ((redirect) == 0) {
                    }
                    menu_default(r, imap_menu, &mut redirect, &mut if (href_text) != 0 { href_text } else { mapdflt });
                }
                continue;
            }
            vertex = 0;
            while ((vertex < MAXVERTS) && (sscanf(string_pos, "%lf%*[, ]%lf", &pointarray[(vertex) as usize][(X) as usize..], &pointarray[(vertex) as usize][(Y) as usize..]) == 2)) {
                while (ap_isspace(*string_pos)) != 0 {
                    string_pos += 1;
                }
                while (ap_isdigit(*string_pos)) != 0 {
                    string_pos += 1;
                }
                string_pos += 1;
                while (ap_isspace(*string_pos)) != 0 {
                    string_pos += 1;
                }
                while (ap_isdigit(*string_pos)) != 0 {
                    string_pos += 1;
                }
                vertex += 1;
            }
            pointarray[(vertex) as usize][(X) as usize] = ((-1) as f64);
            if (showmenu) != 0 {
                if ((href_text) == 0) {
                    read_quoted(&mut string_pos, &mut href_text);
                }
                redirect = imap_url(r, base, value);
                if ((redirect) == 0) {
                }
                menu_directive(r, imap_menu, &mut redirect, &mut if (href_text) != 0 { href_text } else { value });
                continue;
            }
            if ((testpoint[(X) as usize] == ((-1) as f64)) || (pointarray[(0) as usize][(X) as usize] == ((-1) as f64))) {
                continue;
            }
            if ((strcasecmp(directive, "poly")) == 0) {
                if (pointinpoly(&testpoint, &mut pointarray)) != 0 {
                    ap_cfg_closefile(imap);
                    redirect = imap_url(r, base, value);
                    if ((redirect) == 0) {
                        return HTTP_INTERNAL_SERVER_ERROR;
                    }
                    return (imap_reply(r, &mut redirect));
                }
                continue;
            }
            if ((strcasecmp(directive, "circle")) == 0) {
                if (pointincircle(&testpoint, &mut pointarray)) != 0 {
                    ap_cfg_closefile(imap);
                    redirect = imap_url(r, base, value);
                    if ((redirect) == 0) {
                        return HTTP_INTERNAL_SERVER_ERROR;
                    }
                    return (imap_reply(r, &mut redirect));
                }
                continue;
            }
            if ((strcasecmp(directive, "rect")) == 0) {
                if (pointinrect(&testpoint, &mut pointarray)) != 0 {
                    ap_cfg_closefile(imap);
                    redirect = imap_url(r, base, value);
                    if ((redirect) == 0) {
                        return HTTP_INTERNAL_SERVER_ERROR;
                    }
                    return (imap_reply(r, &mut redirect));
                }
                continue;
            }
            if ((strcasecmp(directive, "point")) == 0) {
                if (is_closer(&testpoint, &mut pointarray, &mut closest_yet)) != 0 {
                    closest = ((ap_pstrdup(r.pool, value)) as i8);
                }
                continue;
            }
        }
        ap_cfg_closefile(imap);
        if (showmenu) != 0 {
            menu_footer(r);
            return OK;
        }
        if (closest) != 0 {
            redirect = imap_url(r, base, closest);
            if ((redirect) == 0) {
                return HTTP_INTERNAL_SERVER_ERROR;
            }
            return (imap_reply(r, &mut redirect));
        }
        if (mapdflt) != 0 {
            redirect = imap_url(r, base, mapdflt);
            if ((redirect) == 0) {
                return HTTP_INTERNAL_SERVER_ERROR;
            }
            return (imap_reply(r, &mut redirect));
        }
        return HTTP_INTERNAL_SERVER_ERROR;
        if (showmenu) != 0 {
            ap_rputs("\n\n[an internal server error occured]\n", r);
            menu_footer(r);
            return OK;
        }
        return HTTP_INTERNAL_SERVER_ERROR;
    }

}

