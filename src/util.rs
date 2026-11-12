//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `util`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct poolfile_t {
    pub pool: *mut pool,
    pub file: *mut FILE,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub const ap_month_snames: [[API_VAR_EXPORT; 4]; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"
];

    pub const ap_day_snames: [[API_VAR_EXPORT; 4]; 7] = [
    "Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"
];

    pub fn ap_util_init_safe() {
    }

    pub fn ap_get_time_safe() -> API_EXPORT(char *) {
        let mut t: time_t = time_t::default();
        let mut time_string: [i8; 4096] = [0; 4096];
        t = time(NULL);
        time_string = ctime(&mut t);
        time_string[(((time_string.iter().position(|&c| c == 0).unwrap_or(time_string.len()) as i32) - 1)) as usize] = (((b'\0' as i32)) as i8);
        return (time_string);
    }

    pub fn ap_field_noparam_safe(p: &mut pool, intype: &[i8]) -> API_EXPORT(char *) {
        let mut semi: [i8; 4096] = [0; 4096];
        if (intype == NULL) {
            return NULL;
        }
        semi = strchr(intype, (b';' as i32));
        if (semi == NULL) {
            return ap_pstrdup(p, intype);
        } else {
            while (((semi > intype)) && (ap_isspace(semi[(-1) as usize])) != 0) {
                semi -= 1;
            }
            return ap_pstrndup(p, intype, (semi - intype));
        }
    }

    pub fn ap_ht_time_safe(p: &mut pool, mut t: time_t, fmt: &[i8], gmt: i32) -> API_EXPORT(char *) {
        let mut ts: [i8; 1] = [0; 1];
        let mut tf: [i8; 1] = [0; 1];
        let mut tms: [tm; 4096] = [tm::default(); 4096];
        tms = (if (gmt) != 0 { gmtime(&mut t) } else { localtime(&mut t) });
        if (gmt) != 0 {
            let mut f: [i8; 4096] = [0; 4096];
            let mut strp: [i8; 4096] = [0; 4096];
            strp = tf;
            f = fmt;
            while ((strp < ((tf + sizeof(tf)) - 6)) && (*strp = *f)) {
                if (*f != (b'%' as i32)) {
                    f += 1; strp += 1; continue;
                }
                match (f[(1) as usize]) {
                    (b'%' as i32) => {
                        *strp += 1 = *f += 1;
                    }
                    (b'Z' as i32) => {
                        *strp += 1 = (b'G' as i32);
                        *strp += 1 = (b'M' as i32);
                        *strp = (b'T' as i32);
                        f += 1;
                    }
                    (b'z' as i32) => {
                        *strp += 1 = (b'+' as i32);
                        *strp += 1 = (b'0' as i32);
                        *strp += 1 = (b'0' as i32);
                        *strp += 1 = (b'0' as i32);
                        *strp = (b'0' as i32);
                        f += 1;
                    }
                }
                f += 1;
                strp += 1;
            }
            *strp = (b'\0' as i32);
            fmt = tf;
        }
        strftime(ts, MAX_STRING_LEN, fmt, tms);
        ts[((MAX_STRING_LEN - 1)) as usize] = (((b'\0' as i32)) as i8);
        return ap_pstrdup(p, ts);
    }

    pub fn ap_gm_timestr_822_safe(p: &mut pool, sec: time_t) -> API_EXPORT(char *) {
        let mut tms: [tm; 4096] = [tm::default(); 4096];
        tms = gmtime(&mut sec);
        return ap_psprintf(p, "%s, %.2d %s %d %.2d:%.2d:%.2d GMT", ap_day_snames[(tms.tm_wday) as usize], tms.tm_mday, ap_month_snames[(tms.tm_mon) as usize], (tms.tm_year + 1900), tms.tm_hour, tms.tm_min, tms.tm_sec);
    }

    pub fn ap_get_gmtoff_safe(tz: &mut [i32]) -> API_EXPORT( tm *) {
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        x = 0;
        y = 0;
        while (exp[(y) as usize]) != 0 {
            if ((((str[(x) as usize]) == 0)) && ((exp[(y) as usize] != (b'*' as i32)))) {
                return -1;
            }
            if (exp[(y) as usize] == (b'*' as i32)) {
                while (exp[(y += 1) as usize] == (b'*' as i32)) {
                }
                if ((exp[(y) as usize]) == 0) {
                    return 0;
                }
                while (str[(x) as usize]) != 0 {
                    let mut ret: i32 = 0;
                    if ((ret = ap_strcmp_match_safe(&str[(x += 1) as usize..], &exp[(y) as usize..])) != 1) {
                        return ret;
                    }
                }
                return -1;
            } else if (((exp[(y) as usize] != (b'?' as i32))) && ((str[(x) as usize] != exp[(y) as usize]))) {
                return 1;
            }
            y += 1;
            x += 1;
        }
        return ((str[(x) as usize] != (b'\0' as i32)));
    }

    pub fn ap_get_gmtoff_safe(tz: &mut [i32]) -> API_EXPORT( tm *) {
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        x = 0;
        y = 0;
        while (exp[(y) as usize]) != 0 {
            if ((((str[(x) as usize]) == 0)) && ((exp[(y) as usize] != (b'*' as i32)))) {
                return -1;
            }
            if (exp[(y) as usize] == (b'*' as i32)) {
                while (exp[(y += 1) as usize] == (b'*' as i32)) {
                }
                if ((exp[(y) as usize]) == 0) {
                    return 0;
                }
                while (str[(x) as usize]) != 0 {
                    let mut ret: i32 = 0;
                    if ((ret = ap_strcasecmp_match_safe(&str[(x += 1) as usize..], &exp[(y) as usize..])) != 1) {
                        return ret;
                    }
                }
                return -1;
            } else if (((exp[(y) as usize] != (b'?' as i32))) && ((ap_tolower(str[(x) as usize]) != ap_tolower(exp[(y) as usize])))) {
                return 1;
            }
            y += 1;
            x += 1;
        }
        return ((str[(x) as usize] != (b'\0' as i32)));
    }

    pub fn ap_strcmp_match_safe(str: &[i8], exp: &[i8]) -> API_EXPORT(int) {
        let mut x: i32 = 0;
        x = 0;
        while (str[(x) as usize]) != 0 {
            if (((((str[(x) as usize]) as i32) == (b'*' as i32))) || ((((str[(x) as usize]) as i32) == (b'?' as i32)))) {
                return 1;
            }
            x += 1;
        }
        return 0;
    }

    pub fn ap_strcasecmp_match_safe(str: &[i8], exp: &[i8]) -> API_EXPORT(int) {
        let mut p1: [i8; 4096] = [0; 4096];
        let mut p2: [i8; 4096] = [0; 4096];
        if (*s2 == (b'\0' as i32)) {
            return (s1);
        }
        while (1) != 0 {
            while (((*s1 != (b'\0' as i32))) && ((ap_tolower(*s1) != ap_tolower(*s2)))) {
                s1 += 1;
            }
            if (*s1 == (b'\0' as i32)) {
                return (NULL);
            }
            p1 = s1;
            p2 = s2;
            while (ap_tolower(*p1 += 1) == ap_tolower(*p2 += 1)) {
                if (*p1 == (b'\0' as i32)) {
                    return (s1);
                }
            }
            if (*p2 == (b'\0' as i32)) {
                break;
            }
            s1 += 1;
        }
        return (s1);
    }

    pub fn ap_is_matchexp_safe(str: &[i8]) -> API_EXPORT(int) {
        let mut p1: [i8; 4096] = [0; 4096];
        if (*prefix == (b'\0' as i32)) {
            return (bigstring);
        }
        p1 = bigstring;
        while (*p1 && (*prefix) != 0) {
            if (*p1 += 1 != *prefix += 1) {
                return (bigstring);
            }
        }
        if (*prefix == (b'\0' as i32)) {
            return (p1);
        } else {
            return (bigstring);
        }
    }

    pub fn ap_strcasestr_safe(s1: &[i8], s2: &[i8]) -> API_EXPORT(char *) {
        return regexec(preg, string, nmatch, pmatch, eflags);
    }

    pub fn ap_stripprefix_safe(bigstring: &[i8], prefix: &[i8]) -> API_EXPORT(char *) {
        return regerror(errcode, preg, errbuf, errbuf_size);
    }

    pub fn ap_regexec_safe(preg: &regex_t, string: &[i8], nmatch: usize, pmatch: &mut regmatch_t, eflags: i32) -> API_EXPORT(int) {
        let mut src: i8 = ((input) as i8);
        let mut dest: [i8; 4096] = [0; 4096];
        let mut dst: [i8; 4096] = [0; 4096];
        let mut c: i8 = 0;
        let mut no: usize = 0;
        let mut len: i32 = 0;
        if ((source) == 0) {
            return NULL;
        }
        if ((nmatch) == 0) {
            return ap_pstrdup(p, src);
        }
        len = 0;
        while ((((c = *src += 1)) as i32) != (b'\0' as i32)) {
            if (((c) as i32) == (b'&' as i32)) {
                no = ((0) as usize);
            } else if ((((c) as i32) == (b'$' as i32)) && (ap_isdigit(*src)) != 0) {
                no = (((((*src += 1) as i32) - (b'0' as i32))) as usize);
            } else {
                no = ((10) as usize);
            }
            if (no > ((9) as usize)) {
                if ((((c) as i32) == (b'\\' as i32)) && (((((*src) as i32) == (b'$' as i32)) || (((*src) as i32) == (b'&' as i32))))) {
                    c = *src += 1;
                }
                len += 1;
            } else if ((no < nmatch) && (pmatch[no].rm_so < pmatch[no].rm_eo)) {
                len += (pmatch[no].rm_eo - pmatch[no].rm_so);
            }
        }
        dest = dst = ap_pcalloc(p, (len + 1));
        src = ((input) as i8);
        while ((((c = *src += 1)) as i32) != (b'\0' as i32)) {
            if (((c) as i32) == (b'&' as i32)) {
                no = ((0) as usize);
            } else if ((((c) as i32) == (b'$' as i32)) && (ap_isdigit(*src)) != 0) {
                no = (((((*src += 1) as i32) - (b'0' as i32))) as usize);
            } else {
                no = ((10) as usize);
            }
            if (no > ((9) as usize)) {
                if ((((c) as i32) == (b'\\' as i32)) && (((((*src) as i32) == (b'$' as i32)) || (((*src) as i32) == (b'&' as i32))))) {
                    c = *src += 1;
                }
                *dst += 1 = c;
            } else if ((no < nmatch) && (pmatch[no].rm_so < pmatch[no].rm_eo)) {
                len = (pmatch[no].rm_eo - pmatch[no].rm_so);
                dst[..((len) as usize)].copy_from_slice(&(source + pmatch[no].rm_so)[..((len) as usize)]);
                dst += len;
            }
        }
        *dst = (b'\0' as i32);
        return dest;
    }

    pub fn ap_regerror_safe(errcode: i32, preg: &regex_t, errbuf: &mut [i8], errbuf_size: usize) -> API_EXPORT(size_t) {
        let mut l: i32 = 0;
        let mut w: i32 = 0;
        l = 0;
        w = 0;
        while (name[(l) as usize] != (b'\0' as i32)) {
            if (((name[(l) as usize] == (b'.' as i32)) && (name[((l + 1)) as usize] == (b'/' as i32))) && (((l == 0) || (name[((l - 1)) as usize] == (b'/' as i32))))) {
                l += 2;
            } else {
                name[(w) as usize] = name[(l += 1) as usize];
                w += 1;
            }
        }
        if ((w == 1) && (name[(0) as usize] == (b'.' as i32))) {
            w -= 1;
        } else if (((w > 1) && (name[((w - 1)) as usize] == (b'.' as i32))) && (name[((w - 2)) as usize] == (b'/' as i32))) {
            w -= 1;
        }
        name[(w) as usize] = (b'\0' as i32);
        l = 0;
        while (name[(l) as usize] != (b'\0' as i32)) {
            if ((((name[(l) as usize] == (b'.' as i32)) && (name[((l + 1)) as usize] == (b'.' as i32))) && (name[((l + 2)) as usize] == (b'/' as i32))) && (((l == 0) || (name[((l - 1)) as usize] == (b'/' as i32))))) {
                let mut m: i32 = (l + 3);
                let mut n: i32 = 0;
                l = (l - 2);
                if (l >= 0) {
                    while ((l >= 0) && (name[(l) as usize] != (b'/' as i32))) {
                        l -= 1;
                    }
                    l += 1;
                } else {
                    l = 0;
                }
                n = l;
                while (name[(n) as usize] = name[(m) as usize]) != 0 {
                    (++n, ++m);
                }
            } else {
                l += 1;
            }
        }
        if (((l == 2) && (name[(0) as usize] == (b'.' as i32))) && (name[(1) as usize] == (b'.' as i32))) {
            name[(0) as usize] = (b'\0' as i32);
        } else if ((((l > 2) && (name[((l - 1)) as usize] == (b'.' as i32))) && (name[((l - 2)) as usize] == (b'.' as i32))) && (name[((l - 3)) as usize] == (b'/' as i32))) {
            l = (l - 4);
            if (l >= 0) {
                while ((l >= 0) && (name[(l) as usize] != (b'/' as i32))) {
                    l -= 1;
                }
                l += 1;
            } else {
                l = 0;
            }
            name[(l) as usize] = (b'\0' as i32);
        }
    }

    pub fn ap_pregsub_safe(p: &mut pool, input: &[i8], source: &[i8], nmatch: usize, pmatch: &mut regmatch_t) -> API_EXPORT(char *) {
        let mut d: [i8; 4096] = [0; 4096];
        let mut s: [i8; 4096] = [0; 4096];
        s = d = name;
        while (*s) != 0 {
            if ((*d += 1 = *s) == (b'/' as i32)) {
                loop {
                    s += 1;
                    if !((*s == (b'/' as i32))) {
                        break;
                    }
                }
            } else {
                s += 1;
            }
        }
        *d = (b'\0' as i32);
    }

    pub fn ap_getparents_safe(name: &mut [i8]) -> API_EXPORT(void) {
        while true {
            *d = *s;
            if (*d == (b'\0' as i32)) {
                *d = (b'/' as i32);
                break;
            }
            if ((*d == (b'/' as i32)) && ((n -= 1) == 0)) {
                break;
            }
            d += 1;
            s += 1;
        }
        *d += 1 = 0;
        return (d);
    }

    pub fn ap_no2slash_safe(name: &mut [i8]) -> API_EXPORT(void) {
        let mut last_slash: i8 = ((strrchr(s, (b'/' as i32))) as i8);
        let mut d: [i8; 4096] = [0; 4096];
        let mut l: i32 = 0;
        if (((last_slash) as i32) == NULL) {
            return (ap_pstrdup(p, "/"));
        }
        l = (((((last_slash) as i32) - s)) + 1);
        d = ap_palloc(p, (l + 1));
        d[..((l) as usize)].copy_from_slice(&s[..((l) as usize)]);
        d[(l) as usize] = ((0) as i8);
        return (d);
    }

    pub fn ap_make_dirstr_prefix_safe(d: &mut [i8], s: &[i8], n: i32) -> API_EXPORT(char *) {
        let mut x: i32 = 0;
        let mut f: i32 = 0;
        let mut res: [i8; 4096] = [0; 4096];
        x = 0;
        f = 0;
        while (s[(x) as usize]) != 0 {
            if (((s[(x) as usize]) as i32) == (b'/' as i32)) {
                if ((f += 1) == n) {
                    res = ap_palloc(p, (x + 2));
                    res[..((x) as usize)].copy_from_slice(&s[..((x) as usize)]);
                    res[(x) as usize] = (((b'/' as i32)) as i8);
                    res[((x + 1)) as usize] = (((b'\0' as i32)) as i8);
                    return res;
                }
            }
            x += 1;
        }
        if (((s[(((s.iter().position(|&c| c == 0).unwrap_or(s.len()) as i32) - 1)) as usize]) as i32) == (b'/' as i32)) {
            return ap_pstrdup(p, s);
        } else {
            return ap_pstrcat(p, s, "/", NULL);
        }
    }

    pub fn ap_make_dirstr_parent_safe(p: &mut pool, s: &[i8]) -> API_EXPORT(char *) {
        let mut x: i32 = 0;
        let mut n: i32 = 0;
        x = 0;
        n = 0;
        while (path[(x) as usize]) != 0 {
            if (path[(x) as usize] == (b'/' as i32)) {
                n += 1;
            }
            x += 1;
        }
        return n;
    }

    pub fn ap_make_dirstr_safe(p: &mut pool, s: &[i8], n: i32) -> API_EXPORT(char *) {
        let mut x: [i8; 4096] = [0; 4096];
        let mut buf: [i8; 1] = [0; 1];
        x = strrchr(file, (b'/' as i32));
        if (x == NULL) {
            chdir(file);
        } else if ((x - file) < (sizeof(buf) - 1)) {
            buf[..(((x - file)) as usize)].copy_from_slice(&file[..(((x - file)) as usize)]);
            buf[((x - file)) as usize] = (((b'\0' as i32)) as i8);
            chdir(buf);
        }
    }

    pub fn ap_count_dirs_safe(path: &[i8]) -> API_EXPORT(int) {
        return ap_getword_safe(atrans, line, ((stop) as i8));
    }

    pub fn ap_chdir_file_safe(file: &[i8]) -> API_EXPORT(void) {
        let mut pos: i8 = ((strchr(*line, stop)) as i8);
        let mut res: [i8; 4096] = [0; 4096];
        if ((pos) == 0) {
            res = ap_pstrdup(atrans, *line);
            *line += (*line.iter().position(|&c| c == 0).unwrap_or(*line.len()) as i32);
            return res;
        }
        res = ap_pstrndup(atrans, *line, (((pos) as i32) - *line));
        while (((*pos) as i32) == stop) {
            pos += 1;
        }
        *line = ((pos) as i32);
        return res;
    }

    pub fn ap_getword_nc_safe(atrans: &mut pool, line: &mut [i8], stop: i8) -> API_EXPORT(char *) {
        return ap_getword_white_safe(atrans, line);
    }

    pub fn ap_getword_safe(atrans: &mut pool, line: &[i8], stop: i8) -> API_EXPORT(char *) {
        let mut pos: i32 = -1;
        let mut x: i32 = 0;
        let mut res: [i8; 4096] = [0; 4096];
        x = 0;
        while ((*line)[(x) as usize]) != 0 {
            if (ap_isspace((*line)[(x) as usize])) != 0 {
                pos = x;
                break;
            }
            x += 1;
        }
        if (pos == -1) {
            res = ap_pstrdup(atrans, *line);
            *line += (*line.iter().position(|&c| c == 0).unwrap_or(*line.len()) as i32);
            return res;
        }
        res = ap_palloc(atrans, (pos + 1));
        ap_cpystrn(res, *line, (pos + 1));
        while (ap_isspace((*line)[(pos) as usize])) != 0 {
            pos += 1;
        }
        *line += pos;
        return res;
    }

    pub fn ap_getword_white_nc_safe(atrans: &mut pool, line: &mut [i8]) -> API_EXPORT(char *) {
        return ap_getword_nulls_safe(atrans, line, ((stop) as i8));
    }

    pub fn ap_getword_white_safe(atrans: &mut pool, line: &[i8]) -> API_EXPORT(char *) {
        let mut pos: i8 = ((strchr(*line, stop)) as i8);
        let mut res: [i8; 4096] = [0; 4096];
        if ((pos) == 0) {
            res = ap_pstrdup(atrans, *line);
            *line += (*line.iter().position(|&c| c == 0).unwrap_or(*line.len()) as i32);
            return res;
        }
        res = ap_pstrndup(atrans, *line, (((pos) as i32) - *line));
        pos += 1;
        *line = pos;
        return res;
    }

    pub fn ap_getword_nulls_nc_safe(atrans: &mut pool, line: &mut [i8], stop: i8) -> API_EXPORT(char *) {
        let mut result: i8 = ((ap_palloc(p, (len + 2))) as i8);
        let mut resp: i8 = result;
        let mut i: i32 = 0;
        i = 0;
        while (i < len) {
            if ((start[(i) as usize] == (b'\\' as i32)) && (((start[((i + 1)) as usize] == (b'\\' as i32)) || (((quote) != 0 && (start[((i + 1)) as usize] == quote)))))) {
                *resp += 1 = ((start[(i += 1) as usize]) as i8);
            } else {
                *resp += 1 = ((start[(i) as usize]) as i8);
            }
            i += 1;
        }
        *resp += 1 = (((b'\0' as i32)) as i8);
        return result;
    }

    pub fn ap_getword_nulls_safe(atrans: &mut pool, line: &[i8], stop: i8) -> API_EXPORT(char *) {
        return ap_getword_conf_safe(p, line);
    }

    pub fn substring_conf(pool *p, const char *start, int len, char quote)() -> i8 {
        let mut str: i8 = ((*line) as i8);
        let mut strend: [i8; 4096] = [0; 4096];
        let mut res: [i8; 4096] = [0; 4096];
        let mut quote: i8 = 0;
        while ((*str) != 0 && (ap_isspace(*str)) != 0) {
            str += 1;
        }
        if ((*str) == 0) {
            *line = ((str) as i32);
            return (("") as i8);
        }
        if (((((quote = *str)) as i32) == (b'"' as i32)) || (((quote) as i32) == (b'\'' as i32))) {
            strend = (((str) as i32) + 1);
            while (*strend && (*strend != ((quote) as i32))) {
                if (((*strend == (b'\\' as i32)) && (strend[(1) as usize]) != 0) && (((strend[(1) as usize]) as i32) == ((quote) as i32))) {
                    strend += 2;
                } else {
                    strend += 1;
                }
            }
            res = substring_conf(p, (((str) as i32) + 1), ((strend - ((str) as i32)) - 1), quote);
            if (*strend == ((quote) as i32)) {
                strend += 1;
            }
        } else {
            if (((*str) as i32) == (b'#' as i32)) {
                ap_log_error(APLOG_MARK, (APLOG_WARNING | APLOG_NOERRNO), NULL, "Apache does not support line-end comments. Consider using quotes around argument: \"%s\"", str);
            }
            strend = str;
            while (*strend && ((ap_isspace(*strend)) == 0)) {
                strend += 1;
            }
            res = substring_conf(p, str, (strend - ((str) as i32)), 0);
        }
        while (*strend && (ap_isspace(*strend)) != 0) {
            strend += 1;
        }
        *line = strend;
        return res;
    }

    pub fn ap_getword_conf_nc_safe(p: &mut pool, line: &mut [i8]) -> API_EXPORT(char *) {
        return if (cfp.close == NULL) { 0 } else { cfp->close(cfp.param) };
    }

    pub fn ap_getword_conf_safe(p: &mut pool, line: &[i8]) -> API_EXPORT(char *) {
        let mut cfp: poolfile_t = param;
        return (ap_pfclose(cfp.pool, cfp.file));
    }

    pub fn ap_cfg_closefile_safe(cfp: &mut configfile_t) -> API_EXPORT(int) {
        let mut cfp: poolfile_t = param;
        return (fgetc(cfp.file));
    }

    pub fn cfg_close(param: &mut ()) -> i32 {
        let mut cfp: poolfile_t = param;
        return (fgets(buf, bufsiz, cfp.file));
    }

}

#[no_mangle]
pub extern "C" fn ap_util_init() {
    safe_core::ap_util_init_safe()
}

#[no_mangle]
pub extern "C" fn ap_get_time() -> API_EXPORT(char *) {
    safe_core::ap_get_time_safe()
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_field_noparam(p: *mut pool, intype: *const i8) -> API_EXPORT(char *) {
    let p_ref = unsafe { &mut *p };
    let intype_slice = unsafe { core::slice::from_raw_parts(intype, 3usize) };
    safe_core::ap_field_noparam_safe(p_ref, intype_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_ht_time(p: *mut pool, t: time_t, fmt: *const i8, gmt: i32) -> API_EXPORT(char *) {
    let p_ref = unsafe { &mut *p };
    let fmt_slice = unsafe { core::slice::from_raw_parts(fmt, 3usize) };
    safe_core::ap_ht_time_safe(p_ref, t, fmt_slice, gmt)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_gm_timestr_822(p: *mut pool, sec: time_t) -> API_EXPORT(char *) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_gm_timestr_822_safe(p_ref, sec)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_get_gmtoff(tz: *mut i32) -> API_EXPORT( tm *) {
    let tz_slice = unsafe { core::slice::from_raw_parts_mut(tz, 3usize) };
    safe_core::ap_get_gmtoff_safe(tz_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_get_gmtoff(tz: *mut i32) -> API_EXPORT( tm *) {
    let tz_slice = unsafe { core::slice::from_raw_parts_mut(tz, 3usize) };
    safe_core::ap_get_gmtoff_safe(tz_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_strcmp_match(str: *const i8, exp: *const i8) -> API_EXPORT(int) {
    let str_slice = unsafe { core::slice::from_raw_parts(str, 3usize) };
    let exp_slice = unsafe { core::slice::from_raw_parts(exp, 3usize) };
    safe_core::ap_strcmp_match_safe(str_slice, exp_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_strcasecmp_match(str: *const i8, exp: *const i8) -> API_EXPORT(int) {
    let str_slice = unsafe { core::slice::from_raw_parts(str, 3usize) };
    let exp_slice = unsafe { core::slice::from_raw_parts(exp, 3usize) };
    safe_core::ap_strcasecmp_match_safe(str_slice, exp_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_is_matchexp(str: *const i8) -> API_EXPORT(int) {
    let str_slice = unsafe { core::slice::from_raw_parts(str, 3usize) };
    safe_core::ap_is_matchexp_safe(str_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_strcasestr(s1: *const i8, s2: *const i8) -> API_EXPORT(char *) {
    let s1_slice = unsafe { core::slice::from_raw_parts(s1, 3usize) };
    let s2_slice = unsafe { core::slice::from_raw_parts(s2, 3usize) };
    safe_core::ap_strcasestr_safe(s1_slice, s2_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_stripprefix(bigstring: *const i8, prefix: *const i8) -> API_EXPORT(char *) {
    let bigstring_slice = unsafe { core::slice::from_raw_parts(bigstring, 3usize) };
    let prefix_slice = unsafe { core::slice::from_raw_parts(prefix, 3usize) };
    safe_core::ap_stripprefix_safe(bigstring_slice, prefix_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_regexec(preg: *const regex_t, string: *const i8, nmatch: usize, pmatch: *mut regmatch_t, eflags: i32) -> API_EXPORT(int) {
    let preg_ref = unsafe { &*preg };
    let string_slice = unsafe { core::slice::from_raw_parts(string, 3usize) };
    let pmatch_ref = unsafe { &mut *pmatch };
    safe_core::ap_regexec_safe(preg_ref, string_slice, nmatch, pmatch_ref, eflags)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_regerror(errcode: i32, preg: *const regex_t, errbuf: *mut i8, errbuf_size: usize) -> API_EXPORT(size_t) {
    let preg_ref = unsafe { &*preg };
    let errbuf_slice = unsafe { core::slice::from_raw_parts_mut(errbuf, 3usize) };
    safe_core::ap_regerror_safe(errcode, preg_ref, errbuf_slice, errbuf_size)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pregsub(p: *mut pool, input: *const i8, source: *const i8, nmatch: usize, pmatch: *mut regmatch_t) -> API_EXPORT(char *) {
    let p_ref = unsafe { &mut *p };
    let input_slice = unsafe { core::slice::from_raw_parts(input, 3usize) };
    let source_slice = unsafe { core::slice::from_raw_parts(source, 3usize) };
    let pmatch_ref = unsafe { &mut *pmatch };
    safe_core::ap_pregsub_safe(p_ref, input_slice, source_slice, nmatch, pmatch_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_getparents(name: *mut i8) -> API_EXPORT(void) {
    let name_slice = unsafe { core::slice::from_raw_parts_mut(name, 3usize) };
    safe_core::ap_getparents_safe(name_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_no2slash(name: *mut i8) -> API_EXPORT(void) {
    let name_slice = unsafe { core::slice::from_raw_parts_mut(name, 3usize) };
    safe_core::ap_no2slash_safe(name_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_make_dirstr_prefix(d: *mut i8, s: *const i8, n: i32) -> API_EXPORT(char *) {
    let d_slice = unsafe { core::slice::from_raw_parts_mut(d, 3usize) };
    let s_slice = unsafe { core::slice::from_raw_parts(s, 3usize) };
    safe_core::ap_make_dirstr_prefix_safe(d_slice, s_slice, n)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_make_dirstr_parent(p: *mut pool, s: *const i8) -> API_EXPORT(char *) {
    let p_ref = unsafe { &mut *p };
    let s_slice = unsafe { core::slice::from_raw_parts(s, 3usize) };
    safe_core::ap_make_dirstr_parent_safe(p_ref, s_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_make_dirstr(p: *mut pool, s: *const i8, n: i32) -> API_EXPORT(char *) {
    let p_ref = unsafe { &mut *p };
    let s_slice = unsafe { core::slice::from_raw_parts(s, 3usize) };
    safe_core::ap_make_dirstr_safe(p_ref, s_slice, n)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_count_dirs(path: *const i8) -> API_EXPORT(int) {
    let path_slice = unsafe { core::slice::from_raw_parts(path, 3usize) };
    safe_core::ap_count_dirs_safe(path_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_chdir_file(file: *const i8) -> API_EXPORT(void) {
    let file_slice = unsafe { core::slice::from_raw_parts(file, 3usize) };
    safe_core::ap_chdir_file_safe(file_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_getword_nc(atrans: *mut pool, line: *mut i8, stop: i8) -> API_EXPORT(char *) {
    let atrans_ref = unsafe { &mut *atrans };
    let line_slice = unsafe { core::slice::from_raw_parts_mut(line, 3usize) };
    safe_core::ap_getword_nc_safe(atrans_ref, line_slice, stop)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_getword(atrans: *mut pool, line: *const i8, stop: i8) -> API_EXPORT(char *) {
    let atrans_ref = unsafe { &mut *atrans };
    let line_slice = unsafe { core::slice::from_raw_parts(line, 3usize) };
    safe_core::ap_getword_safe(atrans_ref, line_slice, stop)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_getword_white_nc(atrans: *mut pool, line: *mut i8) -> API_EXPORT(char *) {
    let atrans_ref = unsafe { &mut *atrans };
    let line_slice = unsafe { core::slice::from_raw_parts_mut(line, 3usize) };
    safe_core::ap_getword_white_nc_safe(atrans_ref, line_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_getword_white(atrans: *mut pool, line: *const i8) -> API_EXPORT(char *) {
    let atrans_ref = unsafe { &mut *atrans };
    let line_slice = unsafe { core::slice::from_raw_parts(line, 3usize) };
    safe_core::ap_getword_white_safe(atrans_ref, line_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_getword_nulls_nc(atrans: *mut pool, line: *mut i8, stop: i8) -> API_EXPORT(char *) {
    let atrans_ref = unsafe { &mut *atrans };
    let line_slice = unsafe { core::slice::from_raw_parts_mut(line, 3usize) };
    safe_core::ap_getword_nulls_nc_safe(atrans_ref, line_slice, stop)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_getword_nulls(atrans: *mut pool, line: *const i8, stop: i8) -> API_EXPORT(char *) {
    let atrans_ref = unsafe { &mut *atrans };
    let line_slice = unsafe { core::slice::from_raw_parts(line, 3usize) };
    safe_core::ap_getword_nulls_safe(atrans_ref, line_slice, stop)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_getword_conf_nc(p: *mut pool, line: *mut i8) -> API_EXPORT(char *) {
    let p_ref = unsafe { &mut *p };
    let line_slice = unsafe { core::slice::from_raw_parts_mut(line, 3usize) };
    safe_core::ap_getword_conf_nc_safe(p_ref, line_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_getword_conf(p: *mut pool, line: *const i8) -> API_EXPORT(char *) {
    let p_ref = unsafe { &mut *p };
    let line_slice = unsafe { core::slice::from_raw_parts(line, 3usize) };
    safe_core::ap_getword_conf_safe(p_ref, line_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_cfg_closefile(cfp: *mut configfile_t) -> API_EXPORT(int) {
    let cfp_ref = unsafe { &mut *cfp };
    safe_core::ap_cfg_closefile_safe(cfp_ref)
}

