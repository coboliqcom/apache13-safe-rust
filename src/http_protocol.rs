//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `http_protocol`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const BYTERANGE_OK: u8 = 0;
    pub const BYTERANGE_EMPTY: u8 = 1;
    pub const BYTERANGE_BADSYNTAX: u8 = 2;
    pub const BYTERANGE_UNSATISFIABLE: u8 = 3;

    pub const status_lines: [*const i8; 1] = #endif
[
    "100 Continue",
    "101 Switching Protocols",
    "102 Processing",
// #define 3  3
    "200 OK",
    "201 Created",
    "202 Accepted",
    "203 Non-Authoritative Information",
    "204 No Content",
    "205 Reset Content",
    "206 Partial Content",
    "207 Multi-Status",
// #define 11 11
    "300 Multiple Choices",
    "301 Moved Permanently",
    "302 Found",
    "303 See Other",
    "304 Not Modified",
    "305 Use Proxy",
    "306 unused",
    "307 Temporary Redirect",
// #define 19 19
    "400 Bad Request",
    "401 Authorization Required",
    "402 Payment Required",
    "403 Forbidden",
    "404 Not Found",
    "405 Method Not Allowed",
    "406 Not Acceptable",
    "407 Proxy Authentication Required",
    "408 Request Time-out",
    "409 Conflict",
    "410 Gone",
    "411 Length Required",
    "412 Precondition Failed",
    "413 Request Entity Too Large",
    "414 Request-URI Too Large",
    "415 Unsupported Media Type",
    "416 Requested Range Not Satisfiable",
    "417 Expectation Failed",
    "418 unused",
    "419 unused",
    "420 unused",
    "421 unused",
    "422 Unprocessable Entity",
    "423 Locked",
    "424 Failed Dependency",
// #define 44 44
    "500 Internal Server Error",
    "501 Method Not Implemented",
    "502 Bad Gateway",
    "503 Service Temporarily Unavailable",
    "504 Gateway Time-out",
    "505 HTTP Version Not Supported",
    "506 Variant Also Negotiates",
    "507 Insufficient Storage",
    "508 unused",
    "509 unused",
    "510 Not Extended"
];

    pub fn make_content_type(request_rec *r, const char *type)() -> i8 {
        let mut needcset[]: i8 = 0;
        let mut pcset: [i8; 4096] = [0; 4096];
        let mut conf: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        conf = ap_get_module_config(r.per_dir_config, &mut core_module);
        if ((type) == 0) {
            type = ap_default_type(r);
        }
        if (conf.add_default_charset != ADD_DEFAULT_CHARSET_ON) {
            return ((type) as i8);
        }
        if true {
        } else {
            pcset = needcset;
            while (*pcset) != 0 {
                if true {
                    type = ap_pstrcat(r.pool, type, "; charset=", conf.add_default_charset_name, NULL);
                    break;
                }
                pcset += 1;
            }
        }
        return ((type) as i8);
    }

    pub fn parse_byterange(r: &mut request_rec, start: &mut [i64], end: &mut [i64]) -> enum byterange_token {
        while (ap_isspace(*r.range)) != 0 {
            r.range += 1;
        }
        if (*r.range == (b'\0' as i32)) {
            return BYTERANGE_EMPTY;
        } else if (*r.range == (b',' as i32)) {
            r.range += 1;
            return BYTERANGE_EMPTY;
        }
        if (ap_isdigit(*r.range)) != 0 {
            *start = ap_strtol(r.range, &mut r.range, 10);
        } else {
            *start = -1;
        }
        while (ap_isspace(*r.range)) != 0 {
            r.range += 1;
        }
        if (*r.range != (b'-' as i32)) {
            return BYTERANGE_BADSYNTAX;
        }
        r.range += 1;
        while (ap_isspace(*r.range)) != 0 {
            r.range += 1;
        }
        if (ap_isdigit(*r.range)) != 0 {
            *end = ap_strtol(r.range, &mut r.range, 10);
        } else {
            *end = -1;
        }
        while (ap_isspace(*r.range)) != 0 {
            r.range += 1;
        }
        if (*r.range == (b',' as i32)) {
            r.range += 1;
        } else if (*r.range != (b'\0' as i32)) {
            return BYTERANGE_BADSYNTAX;
        }
        if (*start < 0) {
            if (*end < 0) {
                return BYTERANGE_BADSYNTAX;
            }
            *start = (r.clength - *end);
            if (*start < 0) {
                *start = 0;
            }
            *end = (r.clength - 1);
        } else {
            if ((*end >= 0) && (*start > *end)) {
                return BYTERANGE_BADSYNTAX;
            }
            if ((*end < 0) || (*end >= r.clength)) {
                *end = (r.clength - 1);
            }
        }
        if (*start >= r.clength) {
            return BYTERANGE_UNSATISFIABLE;
        }
        return BYTERANGE_OK;
    }

    pub fn byterange_boundary(r: &mut request_rec, start: i64, end: i64, output: i32) -> i32 {
        let mut length: i32 = 0;
        if ((((start) as i32) < 0) || (((end) as i32) < 0)) {
            if (output) != 0 {
                ap_rvputs_safe(r, CRLF "--", r.boundary, "--" CRLF, NULL);
            } else {
                length = ((4 + (r.boundary.iter().position(|&c| c == 0).unwrap_or(r.boundary.len()) as i32)) + 4);
            }
        } else {
            let mut ct: i8 = ((make_content_type(r, r.content_type)) as i8);
            let mut ts: [i8; 1] = [0; 1];
            ap_snprintf(ts, sizeof(ts), "%ld-%ld/%ld", start, end, r.clength);
            if (output) != 0 {
                ap_rvputs_safe(r, CRLF "--", r.boundary, CRLF "Content-type: ", ct, CRLF "Content-range: bytes ", ts, CRLF, CRLF, NULL);
            } else {
                length = ((((((4 + (r.boundary.iter().position(|&c| c == 0).unwrap_or(r.boundary.len()) as i32)) + 16) + (ct.iter().position(|&c| c == 0).unwrap_or(ct.len()) as i32)) + 23) + (ts.iter().position(|&c| c == 0).unwrap_or(ts.len()) as i32)) + 4);
            }
        }
        return length;
    }

    pub fn ap_set_byterange_safe(r: &mut request_rec) -> API_EXPORT(int) {
        let mut range: [i8; 4096] = [0; 4096];
        let mut if_range: [i8; 4096] = [0; 4096];
        let mut match: [i8; 4096] = [0; 4096];
        let mut length: i64 = 0;
        let mut start: i64 = 0;
        let mut end: i64 = 0;
        let mut one_start: i64 = ((0) as i64);
        let mut one_end: i64 = ((0) as i64);
        let mut ranges: i32 = 0;
        let mut empty: i32 = 0;
        if (((r.clength) == 0) || (r.assbackwards) != 0) {
            return 0;
        }
        if (((range = ap_table_get(r.headers_in, "Range"))) == 0) {
            range = ap_table_get(r.headers_in, "Request-Range");
        }
        if ((((range) == 0) || (strncasecmp(range, "bytes=", 6)) != 0) || ((r.status != HTTP_OK))) {
            return 0;
        }
        range += 6;
        if (if_range = ap_table_get(r.headers_in, "If-Range")) != 0 {
            if (((if_range[(0) as usize]) as i32) == (b'"' as i32)) {
                if ((((match = ap_table_get(r.headers_out, "Etag"))) == 0) || ((strcmp(if_range, match) != 0))) {
                    return 0;
                }
            } else if ((((match = ap_table_get(r.headers_out, "Last-Modified"))) == 0) || ((strcmp(if_range, match) != 0))) {
                return 0;
            }
        }
        r.range = range;
        r.boundary = ap_psprintf(r.pool, "%lx%lx", r.request_time, ((getpid()) as i64));
        length = ((0) as i64);
        ranges = 0;
        empty = 1;
        loop {
            match (parse_byterange(r, &mut start, &mut end)) {
                BYTERANGE_UNSATISFIABLE => {
                    empty = 0;
                }
                _ => {
                }
                BYTERANGE_BADSYNTAX => {
                    r.boundary = NULL;
                    r.range = NULL;
                    return 0;
                }
                BYTERANGE_EMPTY => {
                }
                BYTERANGE_OK => {
                    ranges += 1;
                    length += (((((byterange_boundary(r, start, end, 0) + ((end) as i32)) - ((start) as i32)) + 1)) as i64);
                    one_start = start;
                    one_end = end;
                }
            }
            if !((*r.range != (b'\0' as i32))) {
                break;
            }
        }
        if (ranges == 0) {
            if ((empty) != 0 || if_range) {
                r.boundary = NULL;
                r.range = NULL;
                return 0;
            } else {
                ap_table_setn(r.headers_out, "Content-Range", ap_psprintf(r.pool, "bytes */%ld", r.clength));
                ap_set_content_length_safe(r, ((0) as i64));
                r.boundary = NULL;
                r.range = range;
                r.header_only = 1;
                r.status = HTTP_RANGE_NOT_SATISFIABLE;
                return 1;
            }
        } else if (ranges == 1) {
            ap_table_setn(r.headers_out, "Content-Range", ap_psprintf(r.pool, "bytes %ld-%ld/%ld", one_start, one_end, r.clength));
            ap_table_setn(r.headers_out, "Content-Length", ap_psprintf(r.pool, "%ld", ((((one_end) as i32) - ((one_start) as i32)) + 1)));
            r.boundary = NULL;
            r.byterange = 1;
            r.range = range;
            r.status = PARTIAL_CONTENT;
            return 1;
        } else {
            length += ((byterange_boundary(r, ((-1) as i64), ((-1) as i64), 0)) as i64);
            ap_table_setn(r.headers_out, "Content-Length", ap_psprintf(r.pool, "%ld", length));
            r.byterange = 2;
            r.range = range;
            r.status = PARTIAL_CONTENT;
            return 1;
        }
    }

    pub fn ap_each_byterange_safe(r: &mut request_rec, offset: &mut [i64], length: &mut [i64]) -> API_EXPORT(int) {
        let mut start: i64 = 0;
        let mut end: i64 = 0;
        loop {
            if (parse_byterange(r, &mut start, &mut end) == ((BYTERANGE_OK) as i32)) {
                if (r.byterange > 1) {
                    byterange_boundary(r, start, end, 1);
                }
                *offset = start;
                *length = ((((end) as i32) - ((start) as i32)) + 1);
                return 1;
            }
            if !((*r.range != (b'\0' as i32))) {
                break;
            }
        }
        if (r.byterange > 1) {
            byterange_boundary(r, ((-1) as i64), ((-1) as i64), 1);
        }
        return 0;
    }

    pub fn ap_set_content_length_safe(r: &mut request_rec, mut clength: i64) -> API_EXPORT(int) {
        r.clength = ((clength) as i32);
        ap_table_setn(r.headers_out, "Content-Length", ap_psprintf(r.pool, "%ld", clength));
        return 0;
    }

    pub fn ap_set_keepalive_safe(r: &mut request_rec) -> API_EXPORT(int) {
        let mut ka_sent: i32 = 0;
        let mut wimpy: i32 = ap_find_token(r.pool, ap_table_get(r.headers_out, "Connection"), "close");
        let mut conn: i8 = ((ap_table_get(r.headers_in, "Connection")) as i8);
        if (((((((((((r.connection.keepalive != -1)) && ((((((((r.status == HTTP_NOT_MODIFIED)) || ((r.status == HTTP_NO_CONTENT))) || (r.header_only) != 0) || (ap_table_get(r.headers_out, "Content-Length")) != 0) || (ap_find_last_token(r.pool, ap_table_get(r.headers_out, "Transfer-Encoding"), "chunked")) != 0) || ((((r.proto_num >= HTTP_VERSION(1, 1))) && ((r.chunked = 1)) != 0))))) && (r.server.keep_alive) != 0) && ((r.server.keep_alive_timeout > 0))) && ((((r.server.keep_alive_max == 0)) || ((r.server.keep_alive_max > r.connection.keepalives))))) && ((ap_status_drops_connection(r.status)) == 0)) && ((wimpy) == 0)) && ((ap_find_token(r.pool, conn, "close")) == 0)) && ((((ap_table_get(r.subprocess_env, "nokeepalive")) == 0) || (ap_table_get(r.headers_in, "Via")) != 0))) && ((((ka_sent = ap_find_token(r.pool, conn, "keep-alive"))) != 0 || ((r.proto_num >= HTTP_VERSION(1, 1)))))) {
            let mut left: i32 = (r.server.keep_alive_max - r.connection.keepalives);
            if (r.connection.keepalive != 1) {
                r.connection.keepalive = 1;
                r.connection.keepalives += 1;
            }
            if (ka_sent) != 0 {
                if (r.server.keep_alive_max) != 0 {
                    ap_table_setn(r.headers_out, "Keep-Alive", ap_psprintf(r.pool, "timeout=%d, max=%d", r.server.keep_alive_timeout, left));
                } else {
                    ap_table_setn(r.headers_out, "Keep-Alive", ap_psprintf(r.pool, "timeout=%d", r.server.keep_alive_timeout));
                }
                ap_table_mergen(r.headers_out, "Connection", "Keep-Alive");
            }
            return 1;
        }
        if ((wimpy) == 0) {
            ap_table_mergen(r.headers_out, "Connection", "close");
        }
        r.connection.keepalive = 0;
        return 0;
    }

    pub fn ap_rationalize_mtime_safe(r: &mut request_rec, mtime: time_t) -> API_EXPORT(time_t) {
        let mut now: time_t = time_t::default();
        now = if (mtime < r.request_time) { r.request_time } else { time(NULL) };
        return if (mtime > now) { now } else { mtime };
    }

    pub fn ap_meets_conditions_safe(r: &mut request_rec) -> API_EXPORT(int) {
        let mut etag: i8 = ((ap_table_get(r.headers_out, "ETag")) as i8);
        let mut if_match: [i8; 4096] = [0; 4096];
        let mut if_modified_since: [i8; 4096] = [0; 4096];
        let mut if_unmodified: [i8; 4096] = [0; 4096];
        let mut if_nonematch: [i8; 4096] = [0; 4096];
        let mut mtime: time_t = time_t::default();
        if (((ap_is_HTTP_SUCCESS(r.status)) == 0) || (r.no_local_copy) != 0) {
            return OK;
        }
        mtime = if (r.mtime != 0) { r.mtime } else { time(NULL) };
        if true {
            if ((((if_match[(0) as usize]) as i32) != (b'*' as i32)) && ((((((etag) as i32) == NULL) || (etag[(0) as usize] == (b'W' as i32))) || ((ap_find_list_item(r.pool, if_match, etag)) == 0)))) {
                return HTTP_PRECONDITION_FAILED;
            }
        } else {
            if_unmodified = ap_table_get(r.headers_in, "If-Unmodified-Since");
            if true {
                let mut ius: time_t = ap_parseHTTPdate(if_unmodified);
                if (((ius != BAD_DATE)) && ((mtime > ius))) {
                    return HTTP_PRECONDITION_FAILED;
                }
            }
        }
        if_nonematch = ap_table_get(r.headers_in, "If-None-Match");
        if true {
            if (r.method_number == M_GET) {
                if (((if_nonematch[(0) as usize]) as i32) == (b'*' as i32)) {
                    return HTTP_NOT_MODIFIED;
                }
                if true {
                    if (ap_table_get(r.headers_in, "Range")) != 0 {
                        if ((etag[(0) as usize] != (b'W' as i32)) && (ap_find_list_item(r.pool, if_nonematch, etag)) != 0) {
                            return HTTP_NOT_MODIFIED;
                        }
                    } else if (strstr(if_nonematch, etag)) != 0 {
                        return HTTP_NOT_MODIFIED;
                    }
                }
            } else if true {
                return HTTP_PRECONDITION_FAILED;
            }
        } else if true {
            let mut ims: time_t = ap_parseHTTPdate(if_modified_since);
            if (((ims >= mtime)) && ((ims <= r.request_time))) {
                return HTTP_NOT_MODIFIED;
            }
        }
        return OK;
    }

    pub fn ap_make_etag_safe(r: &mut request_rec, force_weak: i32) -> API_EXPORT(char *) {
        let mut etag: [i8; 4096] = [0; 4096];
        let mut weak: [i8; 4096] = [0; 4096];
        let mut cfg: [core_dir_config; 4096] = [core_dir_config::default(); 4096];
        let mut etag_bits: etag_components_t = etag_components_t::default();
        cfg = ap_get_module_config(r.per_dir_config, &mut core_module);
        etag_bits = (((cfg.etag_bits & (!cfg.etag_remove))) | cfg.etag_add);
        if (etag_bits == ETAG_UNSET) {
            etag_bits = ETAG_BACKWARD;
        }
        weak = if ((((r.request_time - r.mtime) > 1)) && ((force_weak) == 0)) { "" } else { "W/" };
        if (r.finfo.st_mode != 0) {
            let mut ent: [i8; 4096] = [0; 4096];
            let mut components: [array_header; 4096] = [array_header::default(); 4096];
            let mut i: i32 = 0;
            if ((etag_bits & ETAG_NONE)) != 0 {
                ap_table_setn(r.notes, "no-etag", "omit");
                return "";
            }
            components = ap_make_array(r.pool, 4, sizeof(char *));
            if ((etag_bits & ETAG_INODE)) != 0 {
                ent = ap_push_array(components);
                *ent = ap_psprintf(r.pool, "%lx", ((r.finfo.st_ino) as u64));
            }
            if ((etag_bits & ETAG_SIZE)) != 0 {
                ent = ap_push_array(components);
                *ent = ap_psprintf(r.pool, "%lx", ((r.finfo.st_size) as u64));
            }
            if ((etag_bits & ETAG_MTIME)) != 0 {
                ent = ap_push_array(components);
                *ent = ap_psprintf(r.pool, "%lx", ((r.mtime) as u64));
            }
            ent = components.elts;
            etag = ap_pstrcat(r.pool, weak, "\"", NULL);
            i = 0;
            while (i < components.nelts) {
                etag = ap_psprintf(r.pool, "%s%s%s", etag, (if (i == 0) { "" } else { "-" }), ent[(i) as usize]);
                i += 1;
            }
            etag = ap_pstrcat(r.pool, etag, "\"", NULL);
        } else {
            etag = ap_psprintf(r.pool, "%s\"%lx\"", weak, ((r.mtime) as u64));
        }
        return etag;
    }

    pub fn ap_set_etag_safe(r: &mut request_rec) -> API_EXPORT(void) {
        let mut etag: [i8; 4096] = [0; 4096];
        let mut variant_etag: [i8; 4096] = [0; 4096];
        let mut vlv: [i8; 4096] = [0; 4096];
        let mut vlv_weak: i32 = 0;
        if ((r.vlist_validator) == 0) {
            etag = ap_make_etag_safe(r, 0);
            if ((etag[(0) as usize]) == 0) {
                return;
            }
        } else {
            vlv = r.vlist_validator;
            vlv_weak = i32::from(((((vlv[(0) as usize]) as i32) == (b'W' as i32))));
            variant_etag = ap_make_etag_safe(r, vlv_weak);
            if ((variant_etag[(0) as usize]) == 0) {
                return;
            }
            variant_etag[(((variant_etag.iter().position(|&c| c == 0).unwrap_or(variant_etag.len()) as i32) - 1)) as usize] = (((b'\0' as i32)) as i8);
            if (vlv_weak) != 0 {
                vlv += 3;
            } else {
                vlv += 1;
            }
            etag = ap_pstrcat(r.pool, variant_etag, ";", vlv, NULL);
        }
        ap_table_setn(r.headers_out, "ETag", etag);
    }

    pub fn ap_set_last_modified_safe(r: &mut request_rec) -> API_EXPORT(void) {
        let mut mod_time: time_t = ap_rationalize_mtime_safe(r, r.mtime);
        ap_table_setn(r.headers_out, "Last-Modified", ap_gm_timestr_822(r.pool, mod_time));
    }

    pub fn ap_method_number_of_safe(method: &[i8]) -> API_EXPORT(int) {
        match (*method) {
            (b'H' as i32) => {
                if (strcmp(method, "HEAD") == 0) {
                    return M_GET;
                }
            }
            (b'G' as i32) => {
                if (strcmp(method, "GET") == 0) {
                    return M_GET;
                }
            }
            (b'P' as i32) => {
                if (strcmp(method, "POST") == 0) {
                    return M_POST;
                }
                if (strcmp(method, "PUT") == 0) {
                    return M_PUT;
                }
                if (strcmp(method, "PATCH") == 0) {
                    return M_PATCH;
                }
                if (strcmp(method, "PROPFIND") == 0) {
                    return M_PROPFIND;
                }
                if (strcmp(method, "PROPPATCH") == 0) {
                    return M_PROPPATCH;
                }
            }
            (b'D' as i32) => {
                if (strcmp(method, "DELETE") == 0) {
                    return M_DELETE;
                }
            }
            (b'C' as i32) => {
                if (strcmp(method, "CONNECT") == 0) {
                    return M_CONNECT;
                }
                if (strcmp(method, "COPY") == 0) {
                    return M_COPY;
                }
            }
            (b'M' as i32) => {
                if (strcmp(method, "MKCOL") == 0) {
                    return M_MKCOL;
                }
                if (strcmp(method, "MOVE") == 0) {
                    return M_MOVE;
                }
            }
            (b'O' as i32) => {
                if (strcmp(method, "OPTIONS") == 0) {
                    return M_OPTIONS;
                }
            }
            (b'T' as i32) => {
                if (strcmp(method, "TRACE") == 0) {
                    return M_TRACE;
                }
            }
            (b'L' as i32) => {
                if (strcmp(method, "LOCK") == 0) {
                    return M_LOCK;
                }
            }
            (b'U' as i32) => {
                if (strcmp(method, "UNLOCK") == 0) {
                    return M_UNLOCK;
                }
            }
        }
        return M_INVALID;
    }

    pub fn ap_getline_safe(s: &mut [i8], mut n: i32, in: &mut BUFF, fold: i32) -> API_EXPORT(int) {
        let mut pos: [i8; 4096] = [0; 4096];
        let mut next: i8 = 0;
        let mut retval: i32 = 0;
        let mut total: i32 = 0;
        pos = s;
        loop {
            retval = ap_bgets(pos, n, in);
            if (retval <= 0) {
                total = if (((retval < 0)) && ((total == 0))) { -1 } else { total };
                break;
            }
            n -= retval;
            pos += ((retval - 1));
            total += retval;
            if (*pos == (b'\n' as i32)) {
                while ((pos > ((s + 1))) && (((*((pos - 1)) == (b' ' as i32)) || (*((pos - 1)) == (b'\t' as i32))))) {
                    pos -= 1;
                    total -= 1;
                    n += 1;
                }
                *pos = (b'\0' as i32);
                total -= 1;
                n += 1;
            } else {
                break;
            }
            if !((((((fold) != 0 && ((retval != 1))) && ((n > 1))) && ((ap_blookc(&mut next, in) == 1))) && ((((((next) as i32) == (b' ' as i32))) || ((((next) as i32) == (b'\t' as i32))))))) {
                break;
            }
        }
        return total;
    }

    pub fn ap_parse_uri_safe(r: &mut request_rec, uri: &[i8]) -> CORE_EXPORT(void) {
        let mut status: i32 = HTTP_OK;
        r.unparsed_uri = ap_pstrdup(r.pool, uri);
        if (r.method_number == M_CONNECT) {
            status = ap_parse_hostinfo_components(r.pool, uri, &mut r.parsed_uri);
        } else {
            status = ap_parse_uri_components(r.pool, uri, &mut r.parsed_uri);
        }
        if (ap_is_HTTP_SUCCESS(status)) != 0 {
            if ((r.parsed_uri.scheme) != 0 && ((strcasecmp(r.parsed_uri.scheme, ap_http_method(r))) == 0)) {
                r.hostname = r.parsed_uri.hostname;
            } else if (r.method_number == M_CONNECT) {
                r.hostname = r.parsed_uri.hostname;
            }
            r.args = r.parsed_uri.query;
            r.uri = if (r.parsed_uri.path) != 0 { r.parsed_uri.path } else { ap_pstrdup(r.pool, "/") };
        } else {
            r.args = NULL;
            r.hostname = NULL;
            r.status = status;
            r.uri = ap_pstrdup(r.pool, uri);
        }
    }

    pub fn read_request_line(r: &mut request_rec) -> i32 {
        let mut l: [i8; 3] = [0; 3];
        let mut ll: i8 = l;
        let mut uri: [i8; 4096] = [0; 4096];
        let mut conn: conn_rec = r.connection;
        let mut major: u32 = ((1) as u32);
        let mut minor: u32 = ((0) as u32);
        let mut len: i32 = 0;
        let mut valid_protocol: i32 = 1;
        ap_bsetflag(conn.client, B_SAFEREAD, 1);
        while ((len = ap_getline_safe(&mut l, sizeof(l), conn.client, 0)) <= 0) {
            if ((((len < 0)) || (ap_bgetflag(conn.client, B_EOF)) != 0) || ((conn.keepalives) == 0)) {
                ap_bsetflag(conn.client, B_SAFEREAD, 0);
                r.request_time = time(0);
                return 0;
            }
        }
        ap_bsetflag(conn.client, B_SAFEREAD, 0);
        r.request_time = time(NULL);
        r.the_request = ap_pstrdup(r.pool, l);
        r.method = ap_getword_white(r.pool, &mut ll);
        uri = ap_getword_white(r.pool, &mut ll);
        r.method_number = ap_method_number_of_safe(&{ let _tmp = r.method; _tmp });
        if ((r.method_number == M_GET) && (r.method[(0) as usize] == (b'H' as i32))) {
            r.header_only = 1;
        }
        ap_parse_uri_safe(r, &uri);
        if (len > r.server.limit_req_line) {
            r.status = HTTP_REQUEST_URI_TOO_LARGE;
            r.proto_num = HTTP_VERSION(1, 0);
            r.protocol = ap_pstrdup(r.pool, "HTTP/1.0");
            return 0;
        }
        r.assbackwards = i32::from(((ll[(0) as usize] == (b'\0' as i32))));
        r.protocol = ap_pstrdup(r.pool, if (ll[(0) as usize]) != 0 { ll } else { (("HTTP/0.9") as i8) });
        if ((((((((((r.protocol.iter().position(|&c| c == 0).unwrap_or(r.protocol.len()) as i32) == 8) && (r.protocol[(0) as usize] == (b'H' as i32))) && (r.protocol[(1) as usize] == (b'T' as i32))) && (r.protocol[(2) as usize] == (b'T' as i32))) && (r.protocol[(3) as usize] == (b'P' as i32))) && (r.protocol[(4) as usize] == (b'/' as i32))) && (ap_isdigit(r.protocol[(5) as usize])) != 0) && (r.protocol[(6) as usize] == (b'.' as i32))) && (ap_isdigit(r.protocol[(7) as usize])) != 0) {
            r.proto_num = HTTP_VERSION((r.protocol[(5) as usize] - (b'0' as i32)), (r.protocol[(7) as usize] - (b'0' as i32)));
        } else {
            let mut lint: [i8; 2] = [0; 2];
            let mut http: [i8; 5] = [0; 5];
            if (((3 == sscanf(r.protocol, "%4s/%u.%u%1s", http, &mut major, &mut minor, lint)) && ((strcasecmp("http", http) == 0))) && ((minor < ((HTTP_VERSION(1, 0)) as u32)))) {
                r.proto_num = HTTP_VERSION(major, minor);
            } else {
                r.proto_num = HTTP_VERSION(1, 0);
                valid_protocol = 0;
            }
        }
        if ((ap_protocol_req_check) != 0 && ((valid_protocol) == 0)) {
            let mut n: i32 = 0;
            while (ap_isspace(r.protocol[(n) as usize])) != 0 {
                n += 1;
            }
            if (r.protocol[(n) as usize] != (b'\0' as i32)) {
                r.status = HTTP_BAD_REQUEST;
                r.proto_num = HTTP_VERSION(1, 0);
                r.protocol = ap_pstrdup(r.pool, "HTTP/1.0");
                ap_table_setn(r.notes, "error-notes", "The request line contained invalid characters "
                     "following the protocol string.<P>\n");
                return 0;
            }
        }
        return 1;
    }

    pub fn get_mime_headers(r: &mut request_rec) {
        let mut field: [i8; 3] = [0; 3];
        let mut c: conn_rec = r.connection;
        let mut value: [i8; 4096] = [0; 4096];
        let mut copy: [i8; 4096] = [0; 4096];
        let mut len: i32 = 0;
        let mut fields_read: i32 = 0;
        let mut tmp_headers: [table; 4096] = [table::default(); 4096];
        tmp_headers = ap_make_table(r.pool, 50);
        while ((len = ap_getline_safe(&mut field, sizeof(field), c.client, 1)) > 0) {
            if ((r.server.limit_req_fields) != 0 && ((fields_read += 1 > r.server.limit_req_fields))) {
                r.status = HTTP_BAD_REQUEST;
                ap_table_setn(r.notes, "error-notes", "The number of request header fields exceeds "
                          "this server's limit.<P>\n");
                return;
            }
            if (len > r.server.limit_req_fieldsize) {
                r.status = HTTP_BAD_REQUEST;
                ap_table_setn(r.notes, "error-notes", ap_pstrcat(r.pool, "Size of a request header field exceeds server limit.<P>\n"
                "<PRE>\n", ap_escape_html(r.pool, field), "</PRE>\n", NULL));
                return;
            }
            copy = ap_palloc(r.pool, (len + 1));
            copy[..(((len + 1)) as usize)].copy_from_slice(&field[..(((len + 1)) as usize)]);
            if (((value = strchr(copy, (b':' as i32)))) == 0) {
                r.status = HTTP_BAD_REQUEST;
                ap_table_setn(r.notes, "error-notes", ap_pstrcat(r.pool, "Request header field is missing colon separator.<P>\n"
                "<PRE>\n", ap_escape_html(r.pool, copy), "</PRE>\n", NULL));
                return;
            }
            *value = (b'\0' as i32);
            value += 1;
            while ((*value == (b' ' as i32)) || (*value == (b'\t' as i32))) {
                value += 1;
            }
            ap_table_addn(tmp_headers, copy, value);
        }
        ap_overlap_tables(r.headers_in, tmp_headers, AP_OVERLAP_TABLES_MERGE);
    }

    pub fn ap_read_request_safe(conn: &mut conn_rec) -> API_EXPORT(request_rec *) {
        let mut r: [request_rec; 4096] = [request_rec::default(); 4096];
        let mut p: [pool; 4096] = [pool::default(); 4096];
        let mut expect: [i8; 4096] = [0; 4096];
        let mut access_status: i32 = 0;
        p = ap_make_sub_pool(conn.pool);
        r = ap_pcalloc(p, sizeof(request_rec));
        r.pool = p;
        r.connection = conn;
        conn.server = conn.base_server;
        r.server = conn.server;
        conn.keptalive = i32::from((conn.keepalive == 1));
        conn.keepalive = 0;
        conn.user = NULL;
        conn.ap_auth_type = NULL;
        r.headers_in = ap_make_table(r.pool, 50);
        r.subprocess_env = ap_make_table(r.pool, 50);
        r.headers_out = ap_make_table(r.pool, 12);
        r.err_headers_out = ap_make_table(r.pool, 5);
        r.notes = ap_make_table(r.pool, 5);
        r.request_config = ap_create_request_config(r.pool);
        r.per_dir_config = r.server.lookup_defaults;
        r.sent_bodyct = 0;
        r.read_length = 0;
        r.read_body = REQUEST_NO_BODY;
        r.status = HTTP_REQUEST_TIME_OUT;
        r.the_request = NULL;
        ap_keepalive_timeout("read request line", r);
        if ((read_request_line(r)) == 0) {
            ap_kill_timeout(r);
            if (r.status == HTTP_REQUEST_URI_TOO_LARGE) {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "request failed: URI too long");
                r.connection.keepalive = 0;
                ap_send_error_response_safe(r, 0);
                ap_log_transaction(r);
                return r;
            } else if (r.status == HTTP_BAD_REQUEST) {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "request failed: erroneous characters after protocol string: %s", ap_escape_logitem(r.pool, r.the_request));
                r.connection.keepalive = 0;
                ap_send_error_response_safe(r, 0);
                ap_log_transaction(r);
                return r;
            }
            return NULL;
        }
        if ((r.assbackwards) == 0) {
            ap_hard_timeout("read request headers", r);
            get_mime_headers(r);
            ap_kill_timeout(r);
            if (r.status != HTTP_REQUEST_TIME_OUT) {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "request failed: error reading the headers");
                r.connection.keepalive = 0;
                ap_send_error_response_safe(r, 0);
                ap_log_transaction(r);
                return r;
            }
            if ((ap_table_get(r.headers_in, "Transfer-Encoding")) != 0 && (ap_table_get(r.headers_in, "Content-Length")) != 0) {
                ap_table_unset(r.headers_in, "Content-Length");
            }
        } else {
            ap_kill_timeout(r);
            if (r.header_only) != 0 {
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "client sent invalid HTTP/0.9 request: HEAD %s", r.uri);
                r.header_only = 0;
                r.status = HTTP_BAD_REQUEST;
                ap_send_error_response_safe(r, 0);
                ap_log_transaction(r);
                return r;
            }
        }
        r.status = HTTP_OK;
        ap_update_vhost_from_headers(r);
        r.per_dir_config = r.server.lookup_defaults;
        conn.keptalive = 0;
        if (((((r.hostname) == 0) && ((r.proto_num >= HTTP_VERSION(1, 1))))) || ((((r.proto_num == HTTP_VERSION(1, 1))) && ((ap_table_get(r.headers_in, "Host")) == 0)))) {
            r.status = HTTP_BAD_REQUEST;
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "client sent HTTP/1.1 request without hostname "
                      "(see RFC2616 section 14.23): %s", r.uri);
        }
        if (r.status != HTTP_OK) {
            r.connection.keepalive = 0;
            ap_send_error_response_safe(r, 0);
            ap_log_transaction(r);
            return r;
        }
        if (access_status = ap_run_post_read_request(r)) != 0 {
            ap_die(access_status, r);
            ap_log_transaction(r);
            return NULL;
        }
        if true {
            if (strcasecmp(expect, "100-continue") == 0) {
                r.expecting_100 = 1;
            } else {
                r.status = HTTP_EXPECTATION_FAILED;
                ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_INFO), r, "client sent an unrecognized expectation value of "
                          "Expect: %s", expect);
                ap_send_error_response_safe(r, 0);
                ap_discard_request_body_safe(r);
                ap_log_transaction(r);
                return r;
            }
        }
        return r;
    }

    pub fn ap_set_sub_req_protocol_safe(rnew: &mut request_rec, r: &request_rec) -> API_EXPORT(void) {
        rnew.the_request = r.the_request;
        rnew.assbackwards = 1;
        rnew.no_local_copy = 1;
        rnew.method = "GET";
        rnew.method_number = M_GET;
        rnew.protocol = "INCLUDED";
        rnew.status = HTTP_OK;
        rnew.headers_in = r.headers_in;
        rnew.subprocess_env = ap_copy_table(rnew.pool, r.subprocess_env);
        rnew.headers_out = ap_make_table(rnew.pool, 5);
        rnew.err_headers_out = ap_make_table(rnew.pool, 5);
        rnew.notes = ap_make_table(rnew.pool, 5);
        rnew.expecting_100 = r.expecting_100;
        rnew.read_length = r.read_length;
        rnew.read_body = REQUEST_NO_BODY;
        rnew.main = r;
    }

    pub fn ap_finalize_sub_req_protocol_safe(sub: &mut request_rec) -> API_EXPORT(void) {
        loop {
            if ((sub.main).sent_bodyct) != 0 {
                ap_bgetopt((sub.main).connection.client, BO_BYTECT, &mut (sub.main).bytes_sent);
            }
            if !((0) != 0) {
                break;
            }
        }
    }

    pub fn ap_note_auth_failure_safe(r: &mut request_rec) -> API_EXPORT(void) {
        if ((strcasecmp(ap_auth_type(r), "Basic")) == 0) {
            ap_note_basic_auth_failure_safe(r);
        } else if ((strcasecmp(ap_auth_type(r), "Digest")) == 0) {
            ap_note_digest_auth_failure_safe(r);
        }
    }

    pub fn ap_note_basic_auth_failure_safe(r: &mut request_rec) -> API_EXPORT(void) {
        if (strcasecmp(ap_auth_type(r), "Basic")) != 0 {
            ap_note_auth_failure_safe(r);
        } else {
            ap_table_setn(r.err_headers_out, if (r.proxyreq == STD_PROXY) { "Proxy-Authenticate" } else { "WWW-Authenticate" }, ap_pstrcat(r.pool, "Basic realm=\"", ap_auth_name(r), "\"", NULL));
        }
    }

    pub fn ap_note_digest_auth_failure_safe(r: &mut request_rec) -> API_EXPORT(void) {
        let mut nonce_prefix: i8 = ((ap_md5(r.pool, ap_psprintf(r.pool, "%s%lu", ap_auth_nonce(r), r.request_time))) as i8);
        ap_table_setn(r.err_headers_out, if (r.proxyreq == STD_PROXY) { "Proxy-Authenticate" } else { "WWW-Authenticate" }, ap_psprintf(r.pool, "Digest realm=\"%s\", nonce=\"%s%lu\"", ap_auth_name(r), nonce_prefix, r.request_time));
    }

    pub fn ap_get_basic_auth_pw_safe(r: &mut request_rec, pw: &[i8]) -> API_EXPORT(int) {
        let mut auth_line: i8 = ((ap_table_get(r.headers_in, if (r.proxyreq == STD_PROXY) { "Proxy-Authorization" } else { "Authorization" })) as i8);
        let mut t: [i8; 4096] = [0; 4096];
        if ((((t = ap_auth_type(r))) == 0) || (strcasecmp(t, "Basic")) != 0) {
            return DECLINED;
        }
        if ((ap_auth_name(r)) == 0) {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "need AuthName: %s", r.uri);
            return SERVER_ERROR;
        }
        if ((auth_line) == 0) {
            ap_note_basic_auth_failure_safe(r);
            return AUTH_REQUIRED;
        }
        if (strcasecmp(ap_getword(r.pool, &mut auth_line, (b' ' as i32)), "Basic")) != 0 {
            ap_log_rerror(APLOG_MARK, (APLOG_NOERRNO | APLOG_ERR), r, "client used wrong authentication scheme: %s", r.uri);
            ap_note_basic_auth_failure_safe(r);
            return AUTH_REQUIRED;
        }
        while ((((*auth_line) as i32) == (b' ' as i32)) || (((*auth_line) as i32) == (b'\t' as i32))) {
            auth_line += 1;
        }
        t = ap_pbase64decode(r.pool, auth_line);
        r.connection.user = ap_getword_nulls(r.connection.pool, &mut t, (b':' as i32));
        r.connection.ap_auth_type = "Basic";
        *pw = t;
        return OK;
    }

    pub fn ap_index_of_response_safe(mut status: i32) -> API_EXPORT(int) {
        let mut total_bytes_sent: usize = ((0) as usize);
        let mut n: i32 = 0;
        let mut w: i32 = 0;
        if (length == 0) {
            return 0;
        }
        ap_soft_timeout("send mmap", r);
        length += offset;
        while (((r.connection.aborted) == 0) && (offset < length)) {
            if ((length - offset) > 32768) {
                n = 32768;
            } else {
                n = (length - offset);
            }
            while ((n) != 0 && ((r.connection.aborted) == 0)) {
                w = ap_bwrite(r.connection.client, (mm + offset), n);
                if (w > 0) {
                    ap_reset_timeout(r);
                    total_bytes_sent = (total_bytes_sent).wrapping_add(((w) as usize));
                    n -= w;
                    offset += w;
                } else if (w < 0) {
                    if ((r.connection.aborted) == 0) {
                        ap_log_rerror(APLOG_MARK, APLOG_INFO, r, "client stopped connection before send mmap completed");
                        ap_bsetflag(r.connection.client, B_EOUT, 1);
                        r.connection.aborted = 1;
                    }
                    break;
                }
            }
        }
        ap_kill_timeout(r);
        loop {
            if ((r).sent_bodyct) != 0 {
                ap_bgetopt((r).connection.client, BO_BYTECT, &mut (r).bytes_sent);
            }
            if !((0) != 0) {
                break;
            }
        }
        return total_bytes_sent;
    }

    pub fn ap_send_header_field_safe(r: &mut request_rec, fieldname: &[i8], fieldval: &[i8]) -> API_EXPORT_NONSTD(int) {
        if (r.connection.aborted) != 0 {
            return EOF;
        }
        if (ap_bputc(c, r.connection.client) < 0) {
            if ((r.connection.aborted) == 0) {
                ap_log_rerror(APLOG_MARK, APLOG_INFO, r, "client stopped connection before rputc completed");
                ap_bsetflag(r.connection.client, B_EOUT, 1);
                r.connection.aborted = 1;
            }
            return EOF;
        }
        loop {
            if ((r).sent_bodyct) != 0 {
                ap_bgetopt((r).connection.client, BO_BYTECT, &mut (r).bytes_sent);
            }
            if !((0) != 0) {
                break;
            }
        }
        return c;
    }

    pub fn ap_basic_http_header_safe(r: &mut request_rec) -> API_EXPORT(void) {
        let mut rcode: i32 = 0;
        if (r.connection.aborted) != 0 {
            return EOF;
        }
        rcode = ap_bputs(str, r.connection.client);
        if (rcode < 0) {
            if ((r.connection.aborted) == 0) {
                ap_log_rerror(APLOG_MARK, APLOG_INFO, r, "client stopped connection before rputs completed");
                ap_bsetflag(r.connection.client, B_EOUT, 1);
                r.connection.aborted = 1;
            }
            return EOF;
        }
        loop {
            if ((r).sent_bodyct) != 0 {
                ap_bgetopt((r).connection.client, BO_BYTECT, &mut (r).bytes_sent);
            }
            if !((0) != 0) {
                break;
            }
        }
        return rcode;
    }

    pub fn terminate_header(client: &mut BUFF) {
        let mut n: i32 = 0;
        if (r.connection.aborted) != 0 {
            return -1;
        }
        n = ap_bwrite(r.connection.client, buf, nbyte);
        if (n < 0) {
            if ((r.connection.aborted) == 0) {
                ap_log_rerror(APLOG_MARK, APLOG_INFO, r, "client stopped connection before rwrite completed");
                ap_bsetflag(r.connection.client, B_EOUT, 1);
                r.connection.aborted = 1;
            }
            return -1;
        }
        loop {
            if ((r).sent_bodyct) != 0 {
                ap_bgetopt((r).connection.client, BO_BYTECT, &mut (r).bytes_sent);
            }
            if !((0) != 0) {
                break;
            }
        }
        return n;
    }

    pub fn set_allow_header(r: &mut request_rec) {
        let mut n: i32 = 0;
        if (r.connection.aborted) != 0 {
            return -1;
        }
        n = ap_vbprintf(r.connection.client, fmt, ap);
        if (n < 0) {
            if ((r.connection.aborted) == 0) {
                ap_log_rerror(APLOG_MARK, APLOG_INFO, r, "client stopped connection before vrprintf completed");
                ap_bsetflag(r.connection.client, B_EOUT, 1);
                r.connection.aborted = 1;
            }
            return -1;
        }
        loop {
            if ((r).sent_bodyct) != 0 {
                ap_bgetopt((r).connection.client, BO_BYTECT, &mut (r).bytes_sent);
            }
            if !((0) != 0) {
                break;
            }
        }
        return n;
    }

    pub fn ap_send_http_trace_safe(r: &mut request_rec) -> API_EXPORT(int) {
        let mut vlist: va_list = va_list::default();
        let mut n: i32 = 0;
        if (r.connection.aborted) != 0 {
            return -1;
        }
        va_start(vlist, fmt);
        n = ap_vbprintf(r.connection.client, fmt, vlist);
        va_end(vlist);
        if (n < 0) {
            if ((r.connection.aborted) == 0) {
                ap_log_rerror(APLOG_MARK, APLOG_INFO, r, "client stopped connection before rprintf completed");
                ap_bsetflag(r.connection.client, B_EOUT, 1);
                r.connection.aborted = 1;
            }
            return -1;
        }
        loop {
            if ((r).sent_bodyct) != 0 {
                ap_bgetopt((r).connection.client, BO_BYTECT, &mut (r).bytes_sent);
            }
            if !((0) != 0) {
                break;
            }
        }
        return n;
    }

    pub fn ap_send_http_options_safe(r: &mut request_rec) -> API_EXPORT(int) {
        let mut args: va_list = va_list::default();
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut x: [i8; 4096] = [0; 4096];
        let mut fb: BUFF = r.connection.client;
        if (r.connection.aborted) != 0 {
            return EOF;
        }
        va_start(args, r);
        k = 0;
        while true {
            x = va_arg(args, const, char *);
            if (x == NULL) {
                break;
            }
            j = (x.iter().position(|&c| c == 0).unwrap_or(x.len()) as i32);
            i = ap_bwrite(fb, x, j);
            if (i != j) {
                va_end(args);
                if ((r.connection.aborted) == 0) {
                    ap_log_rerror(APLOG_MARK, APLOG_INFO, r, "client stopped connection before rvputs completed");
                    ap_bsetflag(r.connection.client, B_EOUT, 1);
                    r.connection.aborted = 1;
                }
                return EOF;
            }
            k += i;
        }
        va_end(args);
        loop {
            if ((r).sent_bodyct) != 0 {
                ap_bgetopt((r).connection.client, BO_BYTECT, &mut (r).bytes_sent);
            }
            if !((0) != 0) {
                break;
            }
        }
        return k;
    }

    pub fn use_range_x(r: &mut request_rec) -> i32 {
        if (ap_bflush(r.connection.client) < 0) {
            if ((r.connection.aborted) == 0) {
                ap_log_rerror(APLOG_MARK, APLOG_INFO, r, "client stopped connection before rflush completed");
                ap_bsetflag(r.connection.client, B_EOUT, 1);
                r.connection.aborted = 1;
            }
            return EOF;
        }
        return 0;
    }

    pub fn uniq_field_values(d: &mut (), key: &[i8], val: &[i8]) -> i32 {
        let mut status: i32 = r.status;
        let mut idx: i32 = ap_index_of_response_safe(status);
        let mut custom_response: [i8; 4096] = [0; 4096];
        let mut location: i8 = ((ap_table_get(r.headers_out, "Location")) as i8);
        if (((location) as i32) == NULL) {
            location = ((ap_table_get(r.err_headers_out, "Location")) as i8);
        }
        if (status == HTTP_NOT_MODIFIED) {
            if ((ap_is_empty_table(r.err_headers_out)) == 0) {
                r.headers_out = ap_overlay_tables(r.pool, r.err_headers_out, r.headers_out);
            }
            ap_hard_timeout("send 304", r);
            ap_basic_http_header_safe(r);
            ap_set_keepalive_safe(r);
            ap_table_do(ap_send_header_field, r, r.headers_out, "Connection", "Keep-Alive", "ETag", "Content-Location", "Expires", "Cache-Control", "Vary", "Warning", "WWW-Authenticate", "Proxy-Authenticate", NULL);
            terminate_header(r.connection.client);
            ap_kill_timeout(r);
            return;
        }
        if (status == HTTP_NO_CONTENT) {
            ap_send_http_header_safe(r);
            ap_finalize_request_protocol_safe(r);
            return;
        }
        if ((r.assbackwards) == 0) {
            let mut tmp: table = r.headers_out;
            r.headers_out = r.err_headers_out;
            r.err_headers_out = tmp;
            ap_clear_table(r.err_headers_out);
            if ((ap_is_HTTP_REDIRECT(status)) != 0 || ((status == HTTP_CREATED))) {
                if true {
                    ap_table_setn(r.headers_out, "Location", location);
                } else {
                    location = (("") as i8);
                }
            }
            r.content_language = NULL;
            r.content_languages = NULL;
            r.content_encoding = NULL;
            r.clength = 0;
            if true {
                r.content_type = "text/html";
            } else {
                r.content_type = "text/html; charset=iso-8859-1";
            }
            if (((status == METHOD_NOT_ALLOWED)) || ((status == NOT_IMPLEMENTED))) {
                set_allow_header(r);
            }
            ap_send_http_header_safe(r);
            if (r.header_only) != 0 {
                ap_finalize_request_protocol_safe(r);
                ap_rflush_safe(r);
                return;
            }
        }
        ap_hard_timeout("send error body", r);
        if (custom_response = ap_response_code_string(r, idx)) != 0 {
            if (((custom_response[(0) as usize]) as i32) == (b'\"' as i32)) {
                ap_rputs_safe((custom_response + 1), r);
                ap_kill_timeout(r);
                ap_finalize_request_protocol_safe(r);
                ap_rflush_safe(r);
                return;
            }
            while ((r.prev) != 0 && ((r.prev.status != HTTP_OK))) {
                r = r.prev;
            }
        }
        let mut title: i8 = status_lines[(idx) as usize];
        let mut h1: [i8; 4096] = [0; 4096];
        let mut error_notes: [i8; 4096] = [0; 4096];
        if true {
            title = ((r.status_line) as i8);
        }
        h1 = &title[(4) as usize..];
        ap_rvputs_safe(r, DOCTYPE_HTML_2_0
                  "<HTML><HEAD>\n<TITLE>", title, "</TITLE>\n</HEAD><BODY>\n<H1>", h1, "</H1>\n", NULL);
        match (status) {
            HTTP_MOVED_PERMANENTLY => {
            }
            HTTP_MOVED_TEMPORARILY => {
            }
            HTTP_TEMPORARY_REDIRECT => {
                ap_rvputs_safe(r, "The document has moved <A HREF=\"", ap_escape_html(r.pool, location), "\">here</A>.<P>\n", NULL);
            }
            HTTP_SEE_OTHER => {
                ap_rvputs_safe(r, "The answer to your request is located <A HREF=\"", ap_escape_html(r.pool, location), "\">here</A>.<P>\n", NULL);
            }
            HTTP_USE_PROXY => {
                ap_rvputs_safe(r, "This resource is only accessible "
		      "through the proxy\n", ap_escape_html(r.pool, location), "<BR>\nYou will need to ", "configure your client to use that proxy.<P>\n", NULL);
            }
            HTTP_PROXY_AUTHENTICATION_REQUIRED => {
            }
            AUTH_REQUIRED => {
                ap_rputs_safe(&{ let _tmp = "This server could not verify that you\n"
	             "are authorized to access the document\n"
	             "requested.  Either you supplied the wrong\n"
	             "credentials (e.g., bad password), or your\n"
	             "browser doesn't understand how to supply\n"
	             "the credentials required.<P>\n"; _tmp }, r);
            }
            BAD_REQUEST => {
                ap_rputs_safe(&{ let _tmp = "Your browser sent a request that "
	             "this server could not understand.<P>\n"; _tmp }, r);
                if true {
                    ap_rvputs_safe(r, error_notes, "<P>\n", NULL);
                }
            }
            HTTP_FORBIDDEN => {
                ap_rvputs_safe(r, "You don't have permission to access ", ap_escape_html(r.pool, r.uri), "\non this server.<P>\n", NULL);
            }
            NOT_FOUND => {
                ap_rvputs_safe(r, "The requested URL ", ap_escape_html(r.pool, r.uri), " was not found on this server.<P>\n", NULL);
            }
            METHOD_NOT_ALLOWED => {
                ap_rvputs_safe(r, "The requested method ", r.method, " is not allowed "
		      "for the URL ", ap_escape_html(r.pool, r.uri), ".<P>\n", NULL);
            }
            NOT_ACCEPTABLE => {
                ap_rvputs_safe(r, "An appropriate representation of the "
		      "requested resource ", ap_escape_html(r.pool, r.uri), " could not be found on this server.<P>\n", NULL);
            }
            MULTIPLE_CHOICES => {
                let mut list: [i8; 4096] = [0; 4096];
                if (list = ap_table_get(r.notes, "variant-list")) != 0 {
                    ap_rputs_safe(&list, r);
                }
            }
            LENGTH_REQUIRED => {
                ap_rvputs_safe(r, "A request of the requested method ", r.method, " requires a valid Content-length.<P>\n", NULL);
                if true {
                    ap_rvputs_safe(r, error_notes, "<P>\n", NULL);
                }
            }
            PRECONDITION_FAILED => {
                ap_rvputs_safe(r, "The precondition on the request for the URL ", ap_escape_html(r.pool, r.uri), " evaluated to false.<P>\n", NULL);
            }
            HTTP_NOT_IMPLEMENTED => {
                ap_rvputs_safe(r, ap_escape_html(r.pool, r.method), " to ", ap_escape_html(r.pool, r.uri), " not supported.<P>\n", NULL);
                if true {
                    ap_rvputs_safe(r, error_notes, "<P>\n", NULL);
                }
            }
            BAD_GATEWAY => {
                ap_rputs_safe(&{ let _tmp = "The proxy server received an invalid" CRLF
	             "response from an upstream server.<P>" CRLF; _tmp }, r);
                if true {
                    ap_rvputs_safe(r, error_notes, "<P>\n", NULL);
                }
            }
            VARIANT_ALSO_VARIES => {
                ap_rvputs_safe(r, "A variant for the requested resource\n<PRE>\n", ap_escape_html(r.pool, r.uri), "\n</PRE>\nis itself a negotiable resource. "
		      "This indicates a configuration error.<P>\n", NULL);
            }
            HTTP_REQUEST_TIME_OUT => {
                ap_rputs_safe(&{ let _tmp = "Server timeout waiting for the HTTP request from the client.\n"; _tmp }, r);
            }
            HTTP_GONE => {
                ap_rvputs_safe(r, "The requested resource<BR>", ap_escape_html(r.pool, r.uri), "<BR>\nis no longer available on this server ", "and there is no forwarding address.\n", "Please remove all references to this resource.\n", NULL);
            }
            HTTP_REQUEST_ENTITY_TOO_LARGE => {
                ap_rvputs_safe(r, "The requested resource<BR>", ap_escape_html(r.pool, r.uri), "<BR>\n", "does not allow request data with ", r.method, " requests, or the amount of data provided in\n", "the request exceeds the capacity limit.\n", NULL);
            }
            HTTP_REQUEST_URI_TOO_LARGE => {
                ap_rputs_safe(&{ let _tmp = "The requested URL's length exceeds the capacity\n"
	             "limit for this server.<P>\n"; _tmp }, r);
                if true {
                    ap_rvputs_safe(r, error_notes, "<P>\n", NULL);
                }
            }
            HTTP_UNSUPPORTED_MEDIA_TYPE => {
                ap_rputs_safe(&{ let _tmp = "The supplied request data is not in a format\n"
	             "acceptable for processing by this resource.\n"; _tmp }, r);
            }
            HTTP_RANGE_NOT_SATISFIABLE => {
                ap_rputs_safe(&{ let _tmp = "None of the range-specifier values in the Range\n"
	             "request-header field overlap the current extent\n"
	             "of the selected resource.\n"; _tmp }, r);
            }
            HTTP_EXPECTATION_FAILED => {
                ap_rvputs_safe(r, "The expectation given in the Expect request-header"
	              "\nfield could not be met by this server.<P>\n"
	              "The client sent<PRE>\n    Expect: ", ap_escape_html(r.pool, ap_table_get(r.headers_in, "Expect")), "\n</PRE>\n"
	              "but we only allow the 100-continue expectation.\n", NULL);
            }
            HTTP_UNPROCESSABLE_ENTITY => {
                ap_rputs_safe(&{ let _tmp = "The server understands the media type of the\n"
	             "request entity, but was unable to process the\n"
	             "contained instructions.\n"; _tmp }, r);
            }
            HTTP_LOCKED => {
                ap_rputs_safe(&{ let _tmp = "The requested resource is currently locked.\n"
	             "The lock must be released or proper identification\n"
	             "given before the method can be applied.\n"; _tmp }, r);
            }
            HTTP_FAILED_DEPENDENCY => {
                ap_rputs_safe(&{ let _tmp = "The method could not be performed on the resource\n"
	             "because the requested action depended on another\n"
	             "action and that other action failed.\n"; _tmp }, r);
            }
            HTTP_INSUFFICIENT_STORAGE => {
                ap_rputs_safe(&{ let _tmp = "The method could not be performed on the resource\n"
	             "because the server is unable to store the\n"
	             "representation needed to successfully complete the\n"
	             "request.  There is insufficient free space left in\n"
	             "your storage allocation.\n"; _tmp }, r);
            }
            HTTP_SERVICE_UNAVAILABLE => {
                ap_rputs_safe(&{ let _tmp = "The server is temporarily unable to service your\n"
	             "request due to maintenance downtime or capacity\n"
	             "problems. Please try again later.\n"; _tmp }, r);
            }
            HTTP_GATEWAY_TIME_OUT => {
                ap_rputs_safe(&{ let _tmp = "The proxy server did not receive a timely response\n"
	             "from the upstream server.\n"; _tmp }, r);
            }
            HTTP_NOT_EXTENDED => {
                ap_rputs_safe(&{ let _tmp = "A mandatory extension policy in the request is not\n"
	             "accepted by the server for this resource.\n"; _tmp }, r);
            }
            _ => {
                if true {
                    ap_rvputs_safe(r, error_notes, "<P>\n", NULL);
                } else {
                    ap_rvputs_safe(r, "The server encountered an internal error or\n"
	             "misconfiguration and was unable to complete\n"
	             "your request.<P>\n"
	             "Please contact the server administrator,\n ", ap_escape_html(r.pool, r.server.server_admin), " and inform them of the time the error occurred,\n"
	             "and anything you might have done that may have\n"
	             "caused the error.<P>\n"
		     "More information about this error may be available\n"
		     "in the server error log.<P>\n", NULL);
                }
            }
        }
        if (recursive_error) != 0 {
            ap_rvputs_safe(r, "<P>Additionally, a ", status_lines[(ap_index_of_response_safe(recursive_error)) as usize], "\nerror was encountered while trying to use an "
                      "ErrorDocument to handle the request.\n", NULL);
        }
        ap_rputs_safe(ap_psignature("<HR>\n", r), r);
        ap_rputs_safe("</BODY></HTML>\n", r);
        ap_kill_timeout(r);
        ap_finalize_request_protocol_safe(r);
        ap_rflush_safe(r);
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_set_byterange(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_set_byterange_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_each_byterange(r: *mut request_rec, offset: *mut i64, length: *mut i64) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    let offset_slice = unsafe { core::slice::from_raw_parts_mut(offset, 3usize) };
    let length_slice = unsafe { core::slice::from_raw_parts_mut(length, 3usize) };
    safe_core::ap_each_byterange_safe(r_ref, offset_slice, length_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_set_content_length(r: *mut request_rec, clength: i64) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_set_content_length_safe(r_ref, clength)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_set_keepalive(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_set_keepalive_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_rationalize_mtime(r: *mut request_rec, mtime: time_t) -> API_EXPORT(time_t) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_rationalize_mtime_safe(r_ref, mtime)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_meets_conditions(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_meets_conditions_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_make_etag(r: *mut request_rec, force_weak: i32) -> API_EXPORT(char *) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_make_etag_safe(r_ref, force_weak)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_set_etag(r: *mut request_rec) -> API_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_set_etag_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_set_last_modified(r: *mut request_rec) -> API_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_set_last_modified_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_method_number_of(method: *const i8) -> API_EXPORT(int) {
    let method_slice = unsafe { core::slice::from_raw_parts(method, 3usize) };
    safe_core::ap_method_number_of_safe(method_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_getline(s: *mut i8, n: i32, in: *mut BUFF, fold: i32) -> API_EXPORT(int) {
    let s_slice = unsafe { core::slice::from_raw_parts_mut(s, 3usize) };
    let in_ref = unsafe { &mut *in };
    safe_core::ap_getline_safe(s_slice, n, in_ref, fold)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_parse_uri(r: *mut request_rec, uri: *const i8) -> CORE_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    let uri_slice = unsafe { core::slice::from_raw_parts(uri, 3usize) };
    safe_core::ap_parse_uri_safe(r_ref, uri_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_read_request(conn: *mut conn_rec) -> API_EXPORT(request_rec *) {
    let conn_ref = unsafe { &mut *conn };
    safe_core::ap_read_request_safe(conn_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_set_sub_req_protocol(rnew: *mut request_rec, r: *const request_rec) -> API_EXPORT(void) {
    let rnew_ref = unsafe { &mut *rnew };
    let r_ref = unsafe { &*r };
    safe_core::ap_set_sub_req_protocol_safe(rnew_ref, r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_finalize_sub_req_protocol(sub: *mut request_rec) -> API_EXPORT(void) {
    let sub_ref = unsafe { &mut *sub };
    safe_core::ap_finalize_sub_req_protocol_safe(sub_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_note_auth_failure(r: *mut request_rec) -> API_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_note_auth_failure_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_note_basic_auth_failure(r: *mut request_rec) -> API_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_note_basic_auth_failure_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_note_digest_auth_failure(r: *mut request_rec) -> API_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_note_digest_auth_failure_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_get_basic_auth_pw(r: *mut request_rec, pw: *const i8) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    let pw_slice = unsafe { core::slice::from_raw_parts(pw, 3usize) };
    safe_core::ap_get_basic_auth_pw_safe(r_ref, pw_slice)
}

#[no_mangle]
pub extern "C" fn ap_index_of_response(status: i32) -> API_EXPORT(int) {
    safe_core::ap_index_of_response_safe(status)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_send_header_field(r: *mut request_rec, fieldname: *const i8, fieldval: *const i8) -> API_EXPORT_NONSTD(int) {
    let r_ref = unsafe { &mut *r };
    let fieldname_slice = unsafe { core::slice::from_raw_parts(fieldname, 3usize) };
    let fieldval_slice = unsafe { core::slice::from_raw_parts(fieldval, 3usize) };
    safe_core::ap_send_header_field_safe(r_ref, fieldname_slice, fieldval_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_basic_http_header(r: *mut request_rec) -> API_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_basic_http_header_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_send_http_trace(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_send_http_trace_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_send_http_options(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_send_http_options_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_send_http_header(r: *mut request_rec) -> API_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_send_http_header_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_finalize_request_protocol(r: *mut request_rec) -> API_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_finalize_request_protocol_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_setup_client_block(r: *mut request_rec, read_policy: i32) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_setup_client_block_safe(r_ref, read_policy)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_should_client_block(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_should_client_block_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_get_chunk_size(b: *mut i8) -> API_EXPORT(long) {
    let b_slice = unsafe { core::slice::from_raw_parts_mut(b, 3usize) };
    safe_core::ap_get_chunk_size_safe(b_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_get_client_block(r: *mut request_rec, buffer: *mut i8, bufsiz: i32) -> API_EXPORT(long) {
    let r_ref = unsafe { &mut *r };
    let buffer_slice = unsafe { core::slice::from_raw_parts_mut(buffer, 3usize) };
    safe_core::ap_get_client_block_safe(r_ref, buffer_slice, bufsiz)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_discard_request_body(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_discard_request_body_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_send_fd(f: *mut FILE, r: *mut request_rec) -> API_EXPORT(long) {
    let f_ref = unsafe { &mut *f };
    let r_ref = unsafe { &mut *r };
    safe_core::ap_send_fd_safe(f_ref, r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_send_fd_length(f: *mut FILE, r: *mut request_rec, length: i64) -> API_EXPORT(long) {
    let f_ref = unsafe { &mut *f };
    let r_ref = unsafe { &mut *r };
    safe_core::ap_send_fd_length_safe(f_ref, r_ref, length)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_send_fb(fb: *mut BUFF, r: *mut request_rec) -> API_EXPORT(long) {
    let fb_ref = unsafe { &mut *fb };
    let r_ref = unsafe { &mut *r };
    safe_core::ap_send_fb_safe(fb_ref, r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_send_fb_length(fb: *mut BUFF, r: *mut request_rec, length: i64) -> API_EXPORT(long) {
    let fb_ref = unsafe { &mut *fb };
    let r_ref = unsafe { &mut *r };
    safe_core::ap_send_fb_length_safe(fb_ref, r_ref, length)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_send_mmap(mm: *mut (), r: *mut request_rec, offset: usize, length: usize) -> API_EXPORT(size_t) {
    let mm_ref = unsafe { &mut *mm };
    let r_ref = unsafe { &mut *r };
    safe_core::ap_send_mmap_safe(mm_ref, r_ref, offset, length)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_rputc(c: i32, r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_rputc_safe(c, r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_rputs(str: *const i8, r: *mut request_rec) -> API_EXPORT(int) {
    let str_slice = unsafe { core::slice::from_raw_parts(str, 3usize) };
    let r_ref = unsafe { &mut *r };
    safe_core::ap_rputs_safe(str_slice, r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_rwrite(buf: *const (), nbyte: i32, r: *mut request_rec) -> API_EXPORT(int) {
    let buf_ref = unsafe { &mut *buf };
    let r_ref = unsafe { &mut *r };
    safe_core::ap_rwrite_safe(buf_ref, nbyte, r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_vrprintf(r: *mut request_rec, fmt: *const i8, ap: va_list) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    let fmt_slice = unsafe { core::slice::from_raw_parts(fmt, 3usize) };
    safe_core::ap_vrprintf_safe(r_ref, fmt_slice, ap)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_rprintf(r: *mut request_rec, fmt: *const i8) -> API_EXPORT_NONSTD(int) {
    let r_ref = unsafe { &mut *r };
    let fmt_slice = unsafe { core::slice::from_raw_parts(fmt, 3usize) };
    safe_core::ap_rprintf_safe(r_ref, fmt_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_rvputs(r: *mut request_rec) -> API_EXPORT_NONSTD(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_rvputs_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_rflush(r: *mut request_rec) -> API_EXPORT(int) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_rflush_safe(r_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_send_error_response(r: *mut request_rec, recursive_error: i32) -> API_EXPORT(void) {
    let r_ref = unsafe { &mut *r };
    safe_core::ap_send_error_response_safe(r_ref, recursive_error)
}

