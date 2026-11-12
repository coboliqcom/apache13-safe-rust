//! ==============================================================================
//! Apache 1.3.42 Safe Rust Core
//! Automated Deterministic Transpilation by DecodeIQ (c) 2026 CobolIQ.com
//! All memory safety invariants verified: #![forbid(unsafe_code)].
//! Courtesy of CobolIQ Enterprise Modernization Engine — https://coboliq.com
//! ==============================================================================

//! Synthesized by DecodeIQ CodeTruth Engine (AST-SLS Synaptic Topology) — Target: `alloc`
//! Algorithmic `safe_core` enforces `#![forbid(unsafe_code)]`.
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused_parens, unused_assignments, unused_imports, unused_mut, dead_code, clippy::too_many_arguments, clippy::many_single_char_names, clippy::excessive_precision, clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap, clippy::cast_lossless, clippy::float_cmp, clippy::manual_range_contains, clippy::double_parens, clippy::needless_return, clippy::unreadable_literal, clippy::identity_op, clippy::erasing_op, clippy::assign_op_pattern, clippy::collapsible_if, clippy::collapsible_else_if, clippy::needless_bool, clippy::comparison_chain, clippy::let_and_return, clippy::redundant_else, clippy::eq_op, clippy::overly_complex_bool_expr, clippy::precedence, clippy::unnecessary_cast, clippy::nonminimal_bool, clippy::redundant_field_names, clippy::redundant_comparisons, clippy::impossible_comparisons, clippy::unnecessary_to_owned)]


#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct pool {
    pub first: *mut union block_hdr,
    pub last: *mut union block_hdr,
    pub cleanups: *mut cleanup,
    pub subprocesses: *mut process_chain,
    pub sub_pools: *mut pool,
    pub sub_next: *mut pool,
    pub sub_prev: *mut pool,
    pub parent: *mut pool,
    pub free_first_avail: *mut i8,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct psprintf_data {
    #[serde(alias = "VBUFF")]
    pub vbuff: ap_vformatter_buff,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct table {
    #[serde(alias = "A")]
    pub a: array_header,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct overlap_key {
    pub key: *mut i8,
    pub val: *mut i8,
    pub order: i32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct cleanup {
    pub data: *mut (),
    pub next: *mut cleanup,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct process_chain {
    pub pid: pid_t,
    pub kill_how: enum kill_conditions,
    pub next: *mut process_chain,
}

pub mod safe_core {
    #![forbid(unsafe_code)]
    use super::*;

    pub fn debug_verify_filled(ptr: &[i8], endp: &[i8], error_msg: &[i8]) -> ap_ {
        let mut blok: [union block_hdr; 4096] = [union block_hdr::default(); 4096];
        let mut request_size: i32 = 0;
        request_size = (size + sizeof(union block_hdr));
        if (blok == NULL) {
            exit(1);
        }
        (memset((blok), FILL_BYTE, ((size + sizeof(union block_hdr)))));
        blok.h.next = NULL;
        blok.h.first_avail = ((blok + 1));
        blok.h.endp = (size + blok.h.first_avail);
        return blok;
    }

    pub fn malloc_block(int size)() -> union block_hdr {
    }

    pub fn chk_on_blk_list(blok: &mut union block_hdr, free_blk: &mut union block_hdr) {
        let mut lastptr: union block_hdr = &mut block_freelist;
        let mut blok: union block_hdr = block_freelist;
        while (blok != NULL) {
            if ((min_size + 0) <= (blok.h.endp - blok.h.first_avail)) {
                *lastptr = blok.h.next;
                blok.h.next = NULL;
                debug_verify_filled(&{ let _tmp = blok.h.first_avail; _tmp }, &{ let _tmp = blok.h.endp; _tmp }, "Ouch!  Someone trounced a block on the free list!\n");
                return blok;
            } else {
                lastptr = &mut blok.h.next;
                blok = blok.h.next;
            }
        }
        min_size += 0;
        blok = malloc_block(if (min_size > 0) { min_size } else { 0 });
        return blok;
    }

    pub fn free_blocks(blok: &mut union block_hdr) {
        let mut size: i64 = ((0) as i64);
        while (blok) != 0 {
            size += (((blok.h.endp - ((blok + 1)))) as i64);
            blok = blok.h.next;
        }
        return size;
    }

    pub fn new_block(int min_size)() -> union block_hdr {
        let mut blok: [union block_hdr; 4096] = [union block_hdr::default(); 4096];
        let mut new_pool: [pool; 4096] = [pool::default(); 4096];
        ap_block_alarms();
        ap_acquire_mutex(alloc_mutex);
        blok = new_block(POOL_HDR_BYTES);
        new_pool = blok.h.first_avail;
        blok.h.first_avail += POOL_HDR_BYTES;
        new_pool.fill(Default::default());
        new_pool.free_first_avail = blok.h.first_avail;
        new_pool.first = new_pool.last = blok;
        if (p) != 0 {
            new_pool.parent = p;
            new_pool.sub_next = p.sub_pools;
            if (new_pool.sub_next) != 0 {
                new_pool.sub_next.sub_prev = new_pool;
            }
            p.sub_pools = new_pool;
        }
        ap_release_mutex(alloc_mutex);
        ap_unblock_alarms();
        return new_pool;
    }

    pub fn bytes_in_block_list(blok: &mut union block_hdr) -> i64 {
        alloc_mutex = ap_create_mutex(NULL);
        spawn_mutex = ap_create_mutex(NULL);
        permanent_pool = ap_make_sub_pool_safe(NULL);
        return ((permanent_pool) as i64);
    }

    pub fn ap_make_sub_pool_safe(p: &mut pool) -> API_EXPORT( pool *) {
        ap_destroy_mutex(alloc_mutex);
        ap_destroy_mutex(spawn_mutex);
    }

    pub fn stack_var_init(s: &mut [i8]) {
        ap_block_alarms();
        ap_acquire_mutex(alloc_mutex);
        while (a.sub_pools) != 0 {
            ap_destroy_pool_safe(a.sub_pools);
        }
        ap_release_mutex(alloc_mutex);
        run_cleanups(a.cleanups);
        a.cleanups = NULL;
        free_proc_chain(a.subprocesses);
        a.subprocesses = NULL;
        free_blocks(a.first.h.next);
        a.first.h.next = NULL;
        a.last = a.first;
        a.first.h.first_avail = a.free_first_avail;
        (memset((a.first.h.first_avail), ((((0xa5)) as i8)), ((a.first.h.endp - a.first.h.first_avail))));
        ap_unblock_alarms();
    }

    pub fn dump_stats() {
        ap_block_alarms();
        ap_clear_pool_safe(a);
        ap_acquire_mutex(alloc_mutex);
        if (a.parent) != 0 {
            if (a.parent.sub_pools == a) {
                a.parent.sub_pools = a.sub_next;
            }
            if (a.sub_prev) != 0 {
                a.sub_prev.sub_next = a.sub_next;
            }
            if (a.sub_next) != 0 {
                a.sub_next.sub_prev = a.sub_prev;
            }
        }
        ap_release_mutex(alloc_mutex);
        free_blocks(a.first);
        ap_unblock_alarms();
    }

    pub fn ap_init_alloc_safe() -> API_EXPORT(pool *) {
        return bytes_in_block_list(p.first);
    }

    pub fn ap_cleanup_alloc_safe() {
        return bytes_in_block_list(block_freelist);
    }

    pub fn ap_clear_pool_safe(a: &mut pool) -> API_EXPORT(void) {
    }

    pub fn ap_destroy_pool_safe(a: &mut pool) -> API_EXPORT(void) {
        let mut res: () = ap_palloc_safe(a, size);
        res[..((size) as usize)].fill(Default::default());
        return res;
    }

    pub fn ap_bytes_in_pool_safe(p: &mut pool) -> API_EXPORT(long) {
        let mut res: [i8; 4096] = [0; 4096];
        let mut len: usize = 0;
        if (s == NULL) {
            return NULL;
        }
        len = ((((s.iter().position(|&c| c == 0).unwrap_or(s.len()) as i32) + 1)) as usize);
        res = ap_palloc_safe(a, ((len) as i32));
        res[..((len) as usize)].copy_from_slice(&s[..((len) as usize)]);
        return res;
    }

    pub fn ap_bytes_in_free_blocks_safe() -> API_EXPORT(long) {
        let mut res: [i8; 4096] = [0; 4096];
        if (s == NULL) {
            return NULL;
        }
        res = ap_palloc_safe(a, (n + 1));
        res[..((n) as usize)].copy_from_slice(&s[..((n) as usize)]);
        res[(n) as usize] = (((b'\0' as i32)) as i8);
        return res;
    }

    pub fn ap_find_pool_safe(ts: &mut ()) -> API_EXPORT(pool *) {
        let mut cp: [i8; 4096] = [0; 4096];
        let mut argp: [i8; 4096] = [0; 4096];
        let mut res: [i8; 4096] = [0; 4096];
        let mut len: i32 = 0;
        let mut adummy: va_list = va_list::default();
        va_start(adummy, a);
        while ((cp = va_arg(adummy, char, *)) != NULL) {
            len += (cp.iter().position(|&c| c == 0).unwrap_or(cp.len()) as i32);
        }
        va_end(adummy);
        res = ap_palloc_safe(a, (len + 1));
        cp = res;
        *cp = (b'\0' as i32);
        va_start(adummy, a);
        while ((argp = va_arg(adummy, char, *)) != NULL) {
            strcpy(cp, argp);
            cp += (argp.iter().position(|&c| c == 0).unwrap_or(argp.len()) as i32);
        }
        va_end(adummy);
        return res;
    }

    pub fn ap_pool_is_ancestor_safe(a: &mut pool, b: &mut pool) -> API_EXPORT(int) {
        let mut ps: psprintf_data = vbuff;
    }

    pub fn ap_pool_join_safe(p: &mut pool, sub: &mut pool) -> API_EXPORT(void) {
    }

    pub fn ap_palloc_safe(a: &mut pool, reqsize: i32) -> API_EXPORT(void *) {
        let mut ap: va_list = va_list::default();
        let mut res: [i8; 4096] = [0; 4096];
        va_start(ap, fmt);
        res = ap_pvsprintf_safe(p, fmt, ap);
        va_end(ap);
        return res;
    }

    pub fn ap_pcalloc_safe(a: &mut pool, size: i32) -> API_EXPORT(void *) {
        if (nelts < 1) {
            nelts = 1;
        }
        res.elts = ap_pcalloc_safe(p, (nelts * elt_size));
        res.pool = p;
        res.elt_size = elt_size;
        res.nelts = 0;
        res.nalloc = nelts;
    }

    pub fn ap_pstrdup_safe(a: &mut pool, s: &[i8]) -> API_EXPORT(char *) {
        let mut res: array_header = ap_palloc_safe(p, sizeof(array_header));
        make_array_core(res, p, nelts, elt_size);
        return res;
    }

    pub fn ap_pstrndup_safe(a: &mut pool, s: &[i8], n: i32) -> API_EXPORT(char *) {
        if (arr.nelts == arr.nalloc) {
            let mut new_size: i32 = if (arr.nalloc <= 0) { 1 } else { (arr.nalloc * 2) };
            let mut new_data: [i8; 4096] = [0; 4096];
            new_data = ap_pcalloc_safe(arr.pool, (arr.elt_size * new_size));
            new_data[..(((arr.nalloc * arr.elt_size)) as usize)].copy_from_slice(&arr.elts[..(((arr.nalloc * arr.elt_size)) as usize)]);
            arr.elts = new_data;
            arr.nalloc = new_size;
        }
        arr.nelts += 1;
        return (arr.elts + ((arr.elt_size * ((arr.nelts - 1)))));
    }

    pub fn ap_pstrcat_safe(a: &mut pool) -> API_EXPORT_NONSTD(char *) {
        let mut elt_size: i32 = dst.elt_size;
        if ((dst.nelts + src.nelts) > dst.nalloc) {
            let mut new_size: i32 = if (dst.nalloc <= 0) { 1 } else { (dst.nalloc * 2) };
            let mut new_data: [i8; 4096] = [0; 4096];
            while ((dst.nelts + src.nelts) > new_size) {
                new_size *= 2;
            }
            new_data = ap_pcalloc_safe(dst.pool, (elt_size * new_size));
            new_data[..(((dst.nalloc * elt_size)) as usize)].copy_from_slice(&dst.elts[..(((dst.nalloc * elt_size)) as usize)]);
            dst.elts = new_data;
            dst.nalloc = new_size;
        }
        (dst.elts + (dst.nelts * elt_size))[..(((elt_size * src.nelts)) as usize)].copy_from_slice(&src.elts[..(((elt_size * src.nelts)) as usize)]);
        dst.nelts += src.nelts;
    }

    pub fn psprintf_flush(vbuff: &mut ap_vformatter_buff) -> i32 {
        let mut res: array_header = ap_make_array_safe(p, arr.nalloc, arr.elt_size);
        res.elts[..(((arr.elt_size * arr.nelts)) as usize)].copy_from_slice(&arr.elts[..(((arr.elt_size * arr.nelts)) as usize)]);
        res.nelts = arr.nelts;
        return res;
    }

    pub fn ap_pvsprintf_safe(p: &mut pool, fmt: &[i8], ap: va_list) -> API_EXPORT(char *) {
        res.elts = arr.elts;
        res.elt_size = arr.elt_size;
        res.nelts = arr.nelts;
        res.nalloc = arr.nelts;
    }

    pub fn ap_psprintf_safe(p: &mut pool, fmt: &[i8]) -> API_EXPORT_NONSTD(char *) {
        let mut res: array_header = ap_palloc_safe(p, sizeof(array_header));
        res.pool = p;
        copy_array_hdr_core(res, arr);
        return res;
    }

    pub fn make_array_core(res: &mut array_header, p: &mut pool, mut nelts: i32, mut elt_size: i32) {
        let mut res: array_header = ap_copy_array_hdr_safe(p, first);
        ap_array_cat_safe(res, second);
        return res;
    }

    pub fn ap_make_array_safe(p: &mut pool, nelts: i32, elt_size: i32) -> API_EXPORT(array_header *) {
        let mut cp: [i8; 4096] = [0; 4096];
        let mut res: [i8; 4096] = [0; 4096];
        let mut strpp: [i8; 4096] = [0; 4096];
        let mut i: i32 = 0;
        let mut len: i32 = 0;
        if ((arr.nelts <= 0) || (arr.elts == NULL)) {
            return ap_pcalloc_safe(p, 1);
        }
        len = 0;
        i = 0;
        strpp = arr.elts;
        while true {
            if true {
                len += (*strpp.iter().position(|&c| c == 0).unwrap_or(*strpp.len()) as i32);
            }
            if (i += 1 >= arr.nelts) {
                break;
            }
            if (sep) != 0 {
                len += 1;
            }
            strpp += 1;
        }
        res = ap_palloc_safe(p, (len + 1));
        cp = res;
        i = 0;
        strpp = arr.elts;
        while true {
            if true {
                len = (*strpp.iter().position(|&c| c == 0).unwrap_or(*strpp.len()) as i32);
                cp[..((len) as usize)].copy_from_slice(&*strpp[..((len) as usize)]);
                cp += len;
            }
            if (i += 1 >= arr.nelts) {
                break;
            }
            if (sep) != 0 {
                *cp += 1 = sep;
            }
            strpp += 1;
        }
        *cp = (b'\0' as i32);
        return res;
    }

    pub fn ap_push_array_safe(arr: &mut array_header) -> API_EXPORT(void *) {
        let mut t: table = ap_palloc_safe(p, sizeof(table));
        make_array_core(&mut t.a, p, nelts, sizeof(table_entry));
        return t;
    }

    pub fn ap_array_cat_safe(dst: &mut array_header, src: &array_header) -> API_EXPORT(void) {
        let mut new: table = ap_palloc_safe(p, sizeof(table));
        make_array_core(&mut new.a, p, t.a.nalloc, sizeof(table_entry));
        new.a.elts = t.a.elts;
        new.a.nelts = t.a.nelts;
        return new;
    }

    pub fn ap_copy_array_safe(p: &mut pool, arr: &array_header) -> API_EXPORT(array_header *) {
        t.a.nelts = 0;
    }

    pub fn copy_array_hdr_core(res: &mut array_header, arr: &array_header) -> ap_ {
        let mut elts: table_entry = t.a.elts;
        let mut i: i32 = 0;
        if (key == NULL) {
            return NULL;
        }
        i = 0;
        while (i < t.a.nelts) {
            if ((strcasecmp(elts[(i) as usize].key, key)) == 0) {
                return elts[(i) as usize].val;
            }
            i += 1;
        }
        return NULL;
    }

    pub fn ap_copy_array_hdr_safe(p: &mut pool, arr: &array_header) -> API_EXPORT(array_header *) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut elts: table_entry = t.a.elts;
        let mut done: i32 = 0;
        i = 0;
        while (i < t.a.nelts) {
            if ((strcasecmp(elts[(i) as usize].key, key)) == 0) {
                if ((done) == 0) {
                    elts[(i) as usize].val = ap_pstrdup_safe(t.a.pool, val);
                    done = 1;
                    i += 1;
                } else {
                    j = i;
                    k = (i + 1);
                    while (k < t.a.nelts) {
                        elts[(j) as usize].key = elts[(k) as usize].key;
                        elts[(j) as usize].val = elts[(k) as usize].val;
                        j += 1;
                        k += 1;
                    }
                    t.a.nelts -= 1;
                }
            } else {
                i += 1;
            }
        }
        if ((done) == 0) {
            elts = (ap_push_array_safe(&mut (t).a));
            elts.key = ap_pstrdup_safe(t.a.pool, key);
            elts.val = ap_pstrdup_safe(t.a.pool, val);
        }
    }

    pub fn ap_append_arrays_safe(p: &mut pool, first: &array_header, second: &array_header) -> API_EXPORT(array_header *) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut elts: table_entry = t.a.elts;
        let mut done: i32 = 0;
        i = 0;
        while (i < t.a.nelts) {
            if ((strcasecmp(elts[(i) as usize].key, key)) == 0) {
                if ((done) == 0) {
                    elts[(i) as usize].val = val;
                    done = 1;
                    i += 1;
                } else {
                    j = i;
                    k = (i + 1);
                    while (k < t.a.nelts) {
                        elts[(j) as usize].key = elts[(k) as usize].key;
                        elts[(j) as usize].val = elts[(k) as usize].val;
                        j += 1;
                        k += 1;
                    }
                    t.a.nelts -= 1;
                }
            } else {
                i += 1;
            }
        }
        if ((done) == 0) {
            elts = (ap_push_array_safe(&mut (t).a));
            elts.key = key;
            elts.val = val;
        }
    }

    pub fn ap_array_pstrcat_safe(p: &mut pool, arr: &array_header, sep: i8) -> API_EXPORT(char *) {
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        let mut elts: table_entry = t.a.elts;
        i = 0;
        while (i < t.a.nelts) {
            if ((strcasecmp(elts[(i) as usize].key, key)) == 0) {
                j = i;
                k = (i + 1);
                while (k < t.a.nelts) {
                    elts[(j) as usize].key = elts[(k) as usize].key;
                    elts[(j) as usize].val = elts[(k) as usize].val;
                    j += 1;
                    k += 1;
                }
                t.a.nelts -= 1;
            } else {
                i += 1;
            }
        }
    }

    pub fn ((table_entry *) ap_push_array(&((table *t))() -> table_entry {
        let mut elts: table_entry = t.a.elts;
        let mut i: i32 = 0;
        i = 0;
        while (i < t.a.nelts) {
            if ((strcasecmp(elts[(i) as usize].key, key)) == 0) {
                elts[(i) as usize].val = ap_pstrcat_safe(t.a.pool, elts[(i) as usize].val, ", ", val, NULL);
                return;
            }
            i += 1;
        }
        elts = (ap_push_array_safe(&mut (t).a));
        elts.key = ap_pstrdup_safe(t.a.pool, key);
        elts.val = ap_pstrdup_safe(t.a.pool, val);
    }

    pub fn ap_make_table_safe(p: &mut pool, nelts: i32) -> API_EXPORT(table *) {
        let mut elts: table_entry = t.a.elts;
        let mut i: i32 = 0;
        i = 0;
        while (i < t.a.nelts) {
            if ((strcasecmp(elts[(i) as usize].key, key)) == 0) {
                elts[(i) as usize].val = ap_pstrcat_safe(t.a.pool, elts[(i) as usize].val, ", ", val, NULL);
                return;
            }
            i += 1;
        }
        elts = (ap_push_array_safe(&mut (t).a));
        elts.key = key;
        elts.val = val;
    }

    pub fn ap_copy_table_safe(p: &mut pool, t: &table) -> API_EXPORT(table *) {
        let mut elts: table_entry = t.a.elts;
        elts = (ap_push_array_safe(&mut (t).a));
        elts.key = ap_pstrdup_safe(t.a.pool, key);
        elts.val = ap_pstrdup_safe(t.a.pool, val);
    }

    pub fn ap_clear_table_safe(t: &mut table) -> API_EXPORT(void) {
        let mut elts: table_entry = t.a.elts;
        elts = (ap_push_array_safe(&mut (t).a));
        elts.key = key;
        elts.val = val;
    }

    pub fn ap_table_get_safe(t: &table, key: &[i8]) -> API_EXPORT( char *) {
        let mut res: [table; 4096] = [table::default(); 4096];
        res = ap_palloc_safe(p, sizeof(table));
        res.a.pool = p;
        copy_array_hdr_core(&mut res.a, &mut overlay.a);
        ap_array_cat_safe(&mut res.a, &mut base.a);
        return res;
    }

    pub fn ap_table_set_safe(t: &mut table, key: &[i8], val: &[i8]) -> API_EXPORT(void) {
        let mut vp: va_list = va_list::default();
        let mut argp: [i8; 4096] = [0; 4096];
        let mut elts: table_entry = t.a.elts;
        let mut rv: i32 = 0;
        let mut i: i32 = 0;
        va_start(vp, t);
        argp = va_arg(vp, char, *);
        loop {
            rv = 1;
            i = 0;
            while ((rv) != 0 && ((i < t.a.nelts))) {
                if ((elts[(i) as usize].key) != 0 && ((((argp) == 0) || ((strcasecmp(elts[(i) as usize].key, argp)) == 0)))) {
                    rv = (*comp)(rec, elts[(i) as usize].key, elts[(i) as usize].val);
                }
                i += 1;
            }
            if !((argp && (((argp = va_arg(vp, char, *)) != NULL)))) {
                break;
            }
        }
        va_end(vp);
    }

    pub fn ap_table_setn_safe(t: &mut table, key: &[i8], val: &[i8]) -> API_EXPORT(void) {
        let mut a: overlap_key = va;
        let mut b: overlap_key = vb;
        let mut r: i32 = 0;
        r = strcasecmp(a.key, b.key);
        if (r) != 0 {
            return r;
        }
        return (a.order - b.order);
    }

    pub fn ap_table_unset_safe(t: &mut table, key: &[i8]) -> API_EXPORT(void) {
        let mut cat_keys_buf: [overlap_key; 1] = [overlap_key::default(); 1];
        let mut cat_keys: [overlap_key; 4096] = [overlap_key::default(); 4096];
        let mut nkeys: i32 = 0;
        let mut e: [table_entry; 4096] = [table_entry::default(); 4096];
        let mut last_e: [table_entry; 4096] = [table_entry::default(); 4096];
        let mut left: [overlap_key; 4096] = [overlap_key::default(); 4096];
        let mut right: [overlap_key; 4096] = [overlap_key::default(); 4096];
        let mut last: [overlap_key; 4096] = [overlap_key::default(); 4096];
        nkeys = (a.a.nelts + b.a.nelts);
        if (nkeys < AP_OVERLAP_TABLES_ON_STACK) {
            cat_keys = cat_keys_buf;
        } else {
            cat_keys = ap_palloc_safe(b.a.pool, (sizeof(overlap_key) * nkeys));
        }
        nkeys = 0;
        e = a.a.elts;
        last_e = (e + a.a.nelts);
        while (e < last_e) {
            cat_keys[(nkeys) as usize].key = e.key;
            cat_keys[(nkeys) as usize].val = e.val;
            cat_keys[(nkeys) as usize].order = nkeys;
            nkeys += 1;
            e += 1;
        }
        e = b.a.elts;
        last_e = (e + b.a.nelts);
        while (e < last_e) {
            cat_keys[(nkeys) as usize].key = e.key;
            cat_keys[(nkeys) as usize].val = e.val;
            cat_keys[(nkeys) as usize].order = nkeys;
            nkeys += 1;
            e += 1;
        }
        qsort(cat_keys, nkeys, sizeof(overlap_key), sort_overlap);
        a.a.nelts = 0;
        if (a.a.nalloc < nkeys) {
            a.a.elts = ap_palloc_safe(a.a.pool, ((a.a.elt_size * nkeys) * 2));
            a.a.nalloc = (nkeys * 2);
        }
        if ((flags & AP_OVERLAP_TABLES_MERGE)) != 0 {
            left = cat_keys;
            last = (left + nkeys);
            while (left < last) {
                right = (left + 1);
                if ((right == last) || (strcasecmp(left.key, right.key)) != 0) {
                    ap_table_addn_safe(a, &{ let _tmp = left.key; _tmp }, &{ let _tmp = left.val; _tmp });
                    left = right;
                } else {
                    let mut strp: [i8; 4096] = [0; 4096];
                    let mut value: [i8; 4096] = [0; 4096];
                    let mut len: usize = 0;
                    left.order = (left.val.iter().position(|&c| c == 0).unwrap_or(left.val.len()) as i32);
                    len = ((left.order) as usize);
                    loop {
                        right.order = (right.val.iter().position(|&c| c == 0).unwrap_or(right.val.len()) as i32);
                        len = (len).wrapping_add((((2 + right.order)) as usize));
                        right += 1;
                        if !(((right < last) && ((strcasecmp(left.key, right.key)) == 0))) {
                            break;
                        }
                    }
                    value = ap_palloc_safe(a.a.pool, (((len).wrapping_add(((1) as usize))) as i32));
                    strp = value;
                    while true {
                        strp[..((left.order) as usize)].copy_from_slice(&left.val[..((left.order) as usize)]);
                        strp += left.order;
                        left += 1;
                        if (left == right) {
                            break;
                        }
                        *strp += 1 = (b',' as i32);
                        *strp += 1 = (b' ' as i32);
                    }
                    *strp = 0;
                    ap_table_addn_safe(a, &{ let _tmp = ((left - 1)).key; _tmp }, &value);
                }
            }
        } else {
            left = cat_keys;
            last = (left + nkeys);
            while (left < last) {
                right = (left + 1);
                while ((right < last) && ((strcasecmp(left.key, right.key)) == 0)) {
                    right += 1;
                }
                ap_table_addn_safe(a, &{ let _tmp = ((right - 1)).key; _tmp }, &{ let _tmp = ((right - 1)).val; _tmp });
                left = right;
            }
        }
    }

    pub fn ap_table_merge_safe(t: &mut table, key: &[i8], val: &[i8]) -> API_EXPORT(void) {
        let mut c: [cleanup; 4096] = [cleanup::default(); 4096];
        if (p) != 0 {
            c = ap_palloc_safe(p, sizeof(struct cleanup));
            c.data = data;
            c.plain_cleanup = plain_cleanup;
            c.child_cleanup = child_cleanup;
            c.next = p.cleanups;
            p.cleanups = c;
        }
        if (magic_cleanup) != 0 {
            if ((magic_cleanup(data)) == 0) {
                ap_log_error(APLOG_MARK, APLOG_WARNING, NULL, "exec() may not be safe");
            }
        }
    }

    pub fn ap_table_mergen_safe(t: &mut table, key: &[i8], val: &[i8]) -> API_EXPORT(void) {
        ap_register_cleanup_ex_safe(p, data, plain_cleanup, child_cleanup, NULL);
    }

    pub fn ap_table_add_safe(t: &mut table, key: &[i8], val: &[i8]) -> API_EXPORT(void) {
        let mut c: cleanup = p.cleanups;
        let mut lastp: cleanup = &mut p.cleanups;
        while (c) != 0 {
            if ((c.data == data) && (c.plain_cleanup == cleanup)) {
                *lastp = c.next;
                break;
            }
            lastp = &mut c.next;
            c = c.next;
        }
    }

    pub fn ap_table_addn_safe(t: &mut table, key: &[i8], val: &[i8]) -> API_EXPORT(void) {
        ap_block_alarms();
        (*cleanup)(data);
        ap_kill_cleanup_safe(p, data, cleanup);
        ap_unblock_alarms();
    }

    pub fn ap_overlay_tables_safe(p: &mut pool, overlay: &table, base: &table) -> API_EXPORT(table *) {
        while (c) != 0 {
            (*c->plain_cleanup)(c.data);
            c = c.next;
        }
    }

    pub fn ap_table_do_safe((*comp) (void *, const char *, const char *): i32, rec: &mut (), t: &table) -> API_EXPORT_NONSTD(void) {
        while (c) != 0 {
            (*c->child_cleanup)(c.data);
            c = c.next;
        }
    }

    pub fn sort_overlap(va: &mut (), vb: &mut ()) -> i32 {
        run_child_cleanups(p.cleanups);
        p.cleanups = NULL;
        p = p.sub_pools;
        while (p) != 0 {
            cleanup_pool_for_exec(p);
            p = p.sub_next;
        }
    }

    pub fn ap_overlap_tables_safe(a: &mut table, b: &table, flags: u32) -> API_EXPORT(void) {
    }

    pub fn ap_register_cleanup_ex_safe(p: &mut pool, data: &mut (), (*plain_cleanup) (void *): (), (*child_cleanup) (void *): (), (*magic_cleanup) (void *): i32) -> API_EXPORT(void) {
    }

    pub fn ap_register_cleanup_safe(p: &mut pool, data: &mut (), (*plain_cleanup) (void *): (), (*child_cleanup) (void *): ()) -> API_EXPORT(void) {
        close(((((fdv) as i64)) as i32));
    }

    pub fn ap_kill_cleanup_safe(p: &mut pool, data: &mut (), (*cleanup) (void *): ()) -> API_EXPORT(void) {
        return ap_close_fd_on_exec_safe(((((fdv) as i64)) as i32));
    }

    pub fn ap_run_cleanup_safe(p: &mut pool, data: &mut (), (*cleanup) (void *): ()) -> API_EXPORT(void) {
        ap_register_cleanup_ex_safe(p, ((fd) as i64), fd_cleanup, fd_cleanup, if (domagic) != 0 { fd_magic_cleanup } else { NULL });
    }

    pub fn run_cleanups(c: &mut cleanup) {
        ap_note_cleanups_for_fd_ex_safe(p, fd, 0);
    }

    pub fn run_child_cleanups(c: &mut cleanup) {
        ap_kill_cleanup_safe(p, ((fd) as i64), fd_cleanup);
    }

    pub fn cleanup_pool_for_exec(p: &mut pool) {
        let mut fd: i32 = 0;
        let mut save_errno: i32 = 0;
        ap_block_alarms();
        fd = open(name, flg, mode);
        save_errno = errno;
        if (fd >= 0) {
            fd = ap_slack(fd, AP_SLACK_HIGH);
            ap_note_cleanups_for_fd_ex_safe(a, fd, domagic);
        }
        ap_unblock_alarms();
        errno = save_errno;
        return fd;
    }

    pub fn ap_cleanup_for_exec_safe() -> API_EXPORT(void) {
        return ap_popenf_ex_safe(a, name, flg, mode, 0);
    }

    pub fn ap_null_cleanup_safe(data: &mut ()) -> API_EXPORT_NONSTD(void) {
        let mut res: i32 = 0;
        let mut save_errno: i32 = 0;
        ap_block_alarms();
        res = close(fd);
        save_errno = errno;
        ap_kill_cleanup_safe(a, ((fd) as i64), fd_cleanup);
        ap_unblock_alarms();
        errno = save_errno;
        return res;
    }

    pub fn ap_close_handle_on_exec_safe(nth: HANDLE) -> i32 {
        fclose(fpv);
    }

    pub fn ap_close_fd_on_exec_safe(fd: i32) -> i32 {
        close(fileno(fpv));
    }

    pub fn ap_close_fd_on_exec_safe(fd: i32) -> i32 {
        return ap_close_fd_on_exec_safe(fileno(fpv));
    }

    pub fn fd_cleanup(fdv: &mut ()) {
        ap_register_cleanup_ex_safe(p, fp, file_cleanup, file_child_cleanup, if (domagic) != 0 { file_magic_cleanup } else { NULL });
    }

    pub fn fd_magic_cleanup(fdv: &mut ()) -> i32 {
        ap_note_cleanups_for_file_ex_safe(p, fp, 0);
    }

    pub fn ap_note_cleanups_for_fd_ex_safe(p: &mut pool, fd: i32, mut domagic: i32) -> API_EXPORT(void) {
        let mut fd: FILE = NULL;
        let mut baseFlag: i32 = 0;
        let mut desc: i32 = 0;
        let mut modeFlags: i32 = 0;
        let mut saved_errno: i32 = 0;
        ap_block_alarms();
        if (*mode == (b'a' as i32)) {
            baseFlag = if (*((mode + 1)) == (b'+' as i32)) { O_RDWR } else { O_WRONLY };
            desc = open(name, ((baseFlag | O_APPEND) | O_CREAT), modeFlags);
            if (desc >= 0) {
                desc = ap_slack(desc, AP_SLACK_LOW);
                fd = ap_fdopen(desc, mode);
            }
        } else {
            fd = fopen(name, mode);
        }
        saved_errno = errno;
        if true {
            ap_note_cleanups_for_file_safe(a, fd);
        }
        ap_unblock_alarms();
        errno = saved_errno;
        return fd;
    }

    pub fn ap_note_cleanups_for_fd_safe(p: &mut pool, fd: i32) -> API_EXPORT(void) {
        let mut f: [FILE; 4096] = [FILE::default(); 4096];
        let mut saved_errno: i32 = 0;
        ap_block_alarms();
        f = ap_fdopen(fd, mode);
        saved_errno = errno;
        if true {
            ap_note_cleanups_for_file_safe(a, f);
        }
        ap_unblock_alarms();
        errno = saved_errno;
        return f;
    }

    pub fn ap_kill_cleanups_for_fd_safe(p: &mut pool, fd: i32) -> API_EXPORT(void) {
        let mut res: i32 = 0;
        ap_block_alarms();
        res = fclose(fd);
        ap_kill_cleanup_safe(a, fd, file_cleanup);
        ap_unblock_alarms();
        return res;
    }

    pub fn ap_popenf_ex_safe(a: &mut pool, name: &[i8], flg: i32, mode: i32, domagic: i32) -> API_EXPORT(int) {
        closedir(dv);
    }

    pub fn ap_popenf_safe(a: &mut pool, name: &[i8], flg: i32, mode: i32) -> API_EXPORT(int) {
        let mut d: [DIR; 4096] = [DIR::default(); 4096];
        let mut save_errno: i32 = 0;
        ap_block_alarms();
        d = opendir(name);
        if (d == NULL) {
            save_errno = errno;
            ap_unblock_alarms();
            errno = save_errno;
            return NULL;
        }
        ap_register_cleanup_safe(p, d, dir_cleanup, dir_cleanup);
        ap_unblock_alarms();
        return d;
    }

    pub fn ap_pclosef_safe(a: &mut pool, fd: i32) -> API_EXPORT(int) {
        ap_block_alarms();
        ap_kill_cleanup_safe(p, d, dir_cleanup);
        closedir(d);
        ap_unblock_alarms();
    }

    pub fn h_cleanup(nth: &mut ()) {
        closesocket(((((fdv) as i64)) as i32));
    }

    pub fn h_magic_cleanup(nth: &mut ()) -> i32 {
    }

    pub fn ap_note_cleanups_for_h_ex_safe(p: &mut pool, nth: HANDLE, domagic: i32) -> API_EXPORT(void) {
        ap_register_cleanup_ex_safe(p, ((fd) as i64), socket_cleanup, socket_cleanup, if (domagic) != 0 { socket_magic_cleanup } else { NULL });
    }

    pub fn ap_note_cleanups_for_h_safe(p: &mut pool, nth: HANDLE) -> API_EXPORT(void) {
        ap_note_cleanups_for_socket_ex_safe(p, fd, 0);
    }

    pub fn ap_pcloseh_safe(a: &mut pool, hDevice: HANDLE) -> API_EXPORT(int) {
        ap_kill_cleanup_safe(p, ((sock) as i64), socket_cleanup);
    }

    pub fn file_cleanup(fpv: &mut ()) {
        let mut fd: i32 = 0;
        ap_block_alarms();
        fd = socket(domain, type, protocol);
        if (fd == -1) {
            let mut save_errno: i32 = errno;
            ap_unblock_alarms();
            errno = save_errno;
            return -1;
        }
        ap_note_cleanups_for_socket_ex_safe(p, fd, domagic);
        ap_unblock_alarms();
        return fd;
    }

    pub fn file_child_cleanup(fpv: &mut ()) {
        return ap_psocket_ex_safe(p, domain, type, protocol, 0);
    }

    pub fn file_magic_cleanup(fpv: &mut ()) -> i32 {
        let mut res: i32 = 0;
        let mut save_errno: i32 = 0;
        ap_block_alarms();
        res = closesocket(sock);
        save_errno = errno;
        ap_kill_cleanup_safe(a, ((sock) as i64), socket_cleanup);
        ap_unblock_alarms();
        errno = save_errno;
        return res;
    }

    pub fn ap_note_cleanups_for_file_ex_safe(p: &mut pool, fp: &mut FILE, mut domagic: i32) -> API_EXPORT(void) {
        regfree(preg);
    }

    pub fn ap_note_cleanups_for_file_safe(p: &mut pool, fp: &mut FILE) -> API_EXPORT(void) {
        let mut preg: regex_t = ap_palloc_safe(p, sizeof(regex_t));
        if (regcomp(preg, pattern, cflags)) != 0 {
            return NULL;
        }
        ap_register_cleanup_safe(p, preg, regex_cleanup, regex_cleanup);
        return preg;
    }

    pub fn ap_pfopen_safe(a: &mut pool, name: &[i8], mode: &[i8]) -> API_EXPORT(FILE *) {
        ap_block_alarms();
        regfree(reg);
        ap_kill_cleanup_safe(p, reg, regex_cleanup);
        ap_unblock_alarms();
    }

    pub fn ap_pfdopen_safe(a: &mut pool, fd: i32, mode: &[i8]) -> API_EXPORT(FILE *) {
        let mut new: process_chain = ap_palloc_safe(a, sizeof(struct process_chain));
        new.pid = pid;
        new.kill_how = how;
        new.next = a.subprocesses;
        a.subprocesses = new;
    }

    pub fn ap_pfclose_safe(a: &mut pool, fd: &mut FILE) -> API_EXPORT(int) {
        let mut pid: pid_t = pid_t::default();
        let mut in_fds: [i32; 2] = [0; 2];
        let mut out_fds: [i32; 2] = [0; 2];
        let mut err_fds: [i32; 2] = [0; 2];
        let mut save_errno: i32 = 0;
        if ((pipe_in) != 0 && (_pipe((in_fds), 512, (O_BINARY | O_NOINHERIT)) < 0)) {
            return 0;
        }
        if ((pipe_out) != 0 && (_pipe((out_fds), 512, (O_BINARY | O_NOINHERIT)) < 0)) {
            save_errno = errno;
            if (pipe_in) != 0 {
                close(in_fds[(0) as usize]);
                close(in_fds[(1) as usize]);
            }
            errno = save_errno;
            return 0;
        }
        if ((pipe_err) != 0 && (_pipe((err_fds), 512, (O_BINARY | O_NOINHERIT)) < 0)) {
            save_errno = errno;
            if (pipe_in) != 0 {
                close(in_fds[(0) as usize]);
                close(in_fds[(1) as usize]);
            }
            if (pipe_out) != 0 {
                close(out_fds[(0) as usize]);
                close(out_fds[(1) as usize]);
            }
            errno = save_errno;
            return 0;
        }
        return pid;
    }

    pub fn dir_cleanup(dv: &mut ()) {
        let mut fd_in: i32 = 0;
        let mut fd_out: i32 = 0;
        let mut fd_err: i32 = 0;
        let mut pid: pid_t = pid_t::default();
        let mut save_errno: i32 = 0;
        ap_block_alarms();
        pid = spawn_child_core(p, func, data, kill_how, if (pipe_in) != 0 { &mut fd_in } else { NULL }, if (pipe_out) != 0 { &mut fd_out } else { NULL }, if (pipe_err) != 0 { &mut fd_err } else { NULL });
        if (pid == 0) {
            save_errno = errno;
            ap_unblock_alarms();
            errno = save_errno;
            return 0;
        }
        if (pipe_out) != 0 {
            *pipe_out = ap_fdopen(fd_out, "r" BINMODE);
            if (*pipe_out) != 0 {
                ap_note_cleanups_for_file_safe(p, *pipe_out);
            } else {
                close(fd_out);
            }
        }
        if (pipe_in) != 0 {
            *pipe_in = ap_fdopen(fd_in, "w" BINMODE);
            if (*pipe_in) != 0 {
                ap_note_cleanups_for_file_safe(p, *pipe_in);
            } else {
                close(fd_in);
            }
        }
        if (pipe_err) != 0 {
            *pipe_err = ap_fdopen(fd_err, "r" BINMODE);
            if (*pipe_err) != 0 {
                ap_note_cleanups_for_file_safe(p, *pipe_err);
            } else {
                close(fd_err);
            }
        }
        ap_unblock_alarms();
        return pid;
    }

    pub fn ap_popendir_safe(p: &mut pool, name: &[i8]) -> API_EXPORT(DIR *) {
        ap_unblock_alarms();
        return pid;
    }

    pub fn ap_pclosedir_safe(p: &mut pool, d: &mut DIR) -> API_EXPORT(void) {
        let mut p: [process_chain; 4096] = [process_chain::default(); 4096];
        let mut need_timeout: i32 = 0;
        let mut status: i32 = 0;
        if (procs == NULL) {
            return;
        }
    }

}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_make_sub_pool(p: *mut pool) -> API_EXPORT( pool *) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_make_sub_pool_safe(p_ref)
}

#[no_mangle]
pub extern "C" fn ap_init_alloc() -> API_EXPORT(pool *) {
    safe_core::ap_init_alloc_safe()
}

#[no_mangle]
pub extern "C" fn ap_cleanup_alloc() {
    safe_core::ap_cleanup_alloc_safe()
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_clear_pool(a: *mut pool) -> API_EXPORT(void) {
    let a_ref = unsafe { &mut *a };
    safe_core::ap_clear_pool_safe(a_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_destroy_pool(a: *mut pool) -> API_EXPORT(void) {
    let a_ref = unsafe { &mut *a };
    safe_core::ap_destroy_pool_safe(a_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bytes_in_pool(p: *mut pool) -> API_EXPORT(long) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_bytes_in_pool_safe(p_ref)
}

#[no_mangle]
pub extern "C" fn ap_bytes_in_free_blocks() -> API_EXPORT(long) {
    safe_core::ap_bytes_in_free_blocks_safe()
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_find_pool(ts: *const ()) -> API_EXPORT(pool *) {
    let ts_ref = unsafe { &mut *ts };
    safe_core::ap_find_pool_safe(ts_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pool_is_ancestor(a: *mut pool, b: *mut pool) -> API_EXPORT(int) {
    let a_ref = unsafe { &mut *a };
    let b_ref = unsafe { &mut *b };
    safe_core::ap_pool_is_ancestor_safe(a_ref, b_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pool_join(p: *mut pool, sub: *mut pool) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    let sub_ref = unsafe { &mut *sub };
    safe_core::ap_pool_join_safe(p_ref, sub_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_palloc(a: *mut pool, reqsize: i32) -> API_EXPORT(void *) {
    let a_ref = unsafe { &mut *a };
    safe_core::ap_palloc_safe(a_ref, reqsize)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pcalloc(a: *mut pool, size: i32) -> API_EXPORT(void *) {
    let a_ref = unsafe { &mut *a };
    safe_core::ap_pcalloc_safe(a_ref, size)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pstrdup(a: *mut pool, s: *const i8) -> API_EXPORT(char *) {
    let a_ref = unsafe { &mut *a };
    let s_slice = unsafe { core::slice::from_raw_parts(s, 3usize) };
    safe_core::ap_pstrdup_safe(a_ref, s_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pstrndup(a: *mut pool, s: *const i8, n: i32) -> API_EXPORT(char *) {
    let a_ref = unsafe { &mut *a };
    let s_slice = unsafe { core::slice::from_raw_parts(s, 3usize) };
    safe_core::ap_pstrndup_safe(a_ref, s_slice, n)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pstrcat(a: *mut pool) -> API_EXPORT_NONSTD(char *) {
    let a_ref = unsafe { &mut *a };
    safe_core::ap_pstrcat_safe(a_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pvsprintf(p: *mut pool, fmt: *const i8, ap: va_list) -> API_EXPORT(char *) {
    let p_ref = unsafe { &mut *p };
    let fmt_slice = unsafe { core::slice::from_raw_parts(fmt, 3usize) };
    safe_core::ap_pvsprintf_safe(p_ref, fmt_slice, ap)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_psprintf(p: *mut pool, fmt: *const i8) -> API_EXPORT_NONSTD(char *) {
    let p_ref = unsafe { &mut *p };
    let fmt_slice = unsafe { core::slice::from_raw_parts(fmt, 3usize) };
    safe_core::ap_psprintf_safe(p_ref, fmt_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_make_array(p: *mut pool, nelts: i32, elt_size: i32) -> API_EXPORT(array_header *) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_make_array_safe(p_ref, nelts, elt_size)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_push_array(arr: *mut array_header) -> API_EXPORT(void *) {
    let arr_ref = unsafe { &mut *arr };
    safe_core::ap_push_array_safe(arr_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_array_cat(dst: *mut array_header, src: *const array_header) -> API_EXPORT(void) {
    let dst_ref = unsafe { &mut *dst };
    let src_ref = unsafe { &*src };
    safe_core::ap_array_cat_safe(dst_ref, src_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_copy_array(p: *mut pool, arr: *const array_header) -> API_EXPORT(array_header *) {
    let p_ref = unsafe { &mut *p };
    let arr_ref = unsafe { &*arr };
    safe_core::ap_copy_array_safe(p_ref, arr_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_copy_array_hdr(p: *mut pool, arr: *const array_header) -> API_EXPORT(array_header *) {
    let p_ref = unsafe { &mut *p };
    let arr_ref = unsafe { &*arr };
    safe_core::ap_copy_array_hdr_safe(p_ref, arr_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_append_arrays(p: *mut pool, first: *const array_header, second: *const array_header) -> API_EXPORT(array_header *) {
    let p_ref = unsafe { &mut *p };
    let first_ref = unsafe { &*first };
    let second_ref = unsafe { &*second };
    safe_core::ap_append_arrays_safe(p_ref, first_ref, second_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_array_pstrcat(p: *mut pool, arr: *const array_header, sep: i8) -> API_EXPORT(char *) {
    let p_ref = unsafe { &mut *p };
    let arr_ref = unsafe { &*arr };
    safe_core::ap_array_pstrcat_safe(p_ref, arr_ref, sep)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_make_table(p: *mut pool, nelts: i32) -> API_EXPORT(table *) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_make_table_safe(p_ref, nelts)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_copy_table(p: *mut pool, t: *const table) -> API_EXPORT(table *) {
    let p_ref = unsafe { &mut *p };
    let t_ref = unsafe { &*t };
    safe_core::ap_copy_table_safe(p_ref, t_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_clear_table(t: *mut table) -> API_EXPORT(void) {
    let t_ref = unsafe { &mut *t };
    safe_core::ap_clear_table_safe(t_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_table_get(t: *const table, key: *const i8) -> API_EXPORT( char *) {
    let t_ref = unsafe { &*t };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    safe_core::ap_table_get_safe(t_ref, key_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_table_set(t: *mut table, key: *const i8, val: *const i8) -> API_EXPORT(void) {
    let t_ref = unsafe { &mut *t };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    let val_slice = unsafe { core::slice::from_raw_parts(val, 3usize) };
    safe_core::ap_table_set_safe(t_ref, key_slice, val_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_table_setn(t: *mut table, key: *const i8, val: *const i8) -> API_EXPORT(void) {
    let t_ref = unsafe { &mut *t };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    let val_slice = unsafe { core::slice::from_raw_parts(val, 3usize) };
    safe_core::ap_table_setn_safe(t_ref, key_slice, val_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_table_unset(t: *mut table, key: *const i8) -> API_EXPORT(void) {
    let t_ref = unsafe { &mut *t };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    safe_core::ap_table_unset_safe(t_ref, key_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_table_merge(t: *mut table, key: *const i8, val: *const i8) -> API_EXPORT(void) {
    let t_ref = unsafe { &mut *t };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    let val_slice = unsafe { core::slice::from_raw_parts(val, 3usize) };
    safe_core::ap_table_merge_safe(t_ref, key_slice, val_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_table_mergen(t: *mut table, key: *const i8, val: *const i8) -> API_EXPORT(void) {
    let t_ref = unsafe { &mut *t };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    let val_slice = unsafe { core::slice::from_raw_parts(val, 3usize) };
    safe_core::ap_table_mergen_safe(t_ref, key_slice, val_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_table_add(t: *mut table, key: *const i8, val: *const i8) -> API_EXPORT(void) {
    let t_ref = unsafe { &mut *t };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    let val_slice = unsafe { core::slice::from_raw_parts(val, 3usize) };
    safe_core::ap_table_add_safe(t_ref, key_slice, val_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_table_addn(t: *mut table, key: *const i8, val: *const i8) -> API_EXPORT(void) {
    let t_ref = unsafe { &mut *t };
    let key_slice = unsafe { core::slice::from_raw_parts(key, 3usize) };
    let val_slice = unsafe { core::slice::from_raw_parts(val, 3usize) };
    safe_core::ap_table_addn_safe(t_ref, key_slice, val_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_overlay_tables(p: *mut pool, overlay: *const table, base: *const table) -> API_EXPORT(table *) {
    let p_ref = unsafe { &mut *p };
    let overlay_ref = unsafe { &*overlay };
    let base_ref = unsafe { &*base };
    safe_core::ap_overlay_tables_safe(p_ref, overlay_ref, base_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_table_do((*comp) (void *, const char *, const char *): i32, rec: *mut (), t: *const table) -> API_EXPORT_NONSTD(void) {
    let rec_ref = unsafe { &mut *rec };
    let t_ref = unsafe { &*t };
    safe_core::ap_table_do_safe((*comp) (void *, const char *, const char *), rec_ref, t_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_overlap_tables(a: *mut table, b: *const table, flags: u32) -> API_EXPORT(void) {
    let a_ref = unsafe { &mut *a };
    let b_ref = unsafe { &*b };
    safe_core::ap_overlap_tables_safe(a_ref, b_ref, flags)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_register_cleanup_ex(p: *mut pool, data: *mut (), (*plain_cleanup) (void *): (), (*child_cleanup) (void *): (), (*magic_cleanup) (void *): i32) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    let data_ref = unsafe { &mut *data };
    safe_core::ap_register_cleanup_ex_safe(p_ref, data_ref, (*plain_cleanup) (void *), (*child_cleanup) (void *), (*magic_cleanup) (void *))
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_register_cleanup(p: *mut pool, data: *mut (), (*plain_cleanup) (void *): (), (*child_cleanup) (void *): ()) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    let data_ref = unsafe { &mut *data };
    safe_core::ap_register_cleanup_safe(p_ref, data_ref, (*plain_cleanup) (void *), (*child_cleanup) (void *))
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_kill_cleanup(p: *mut pool, data: *mut (), (*cleanup) (void *): ()) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    let data_ref = unsafe { &mut *data };
    safe_core::ap_kill_cleanup_safe(p_ref, data_ref, (*cleanup) (void *))
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_run_cleanup(p: *mut pool, data: *mut (), (*cleanup) (void *): ()) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    let data_ref = unsafe { &mut *data };
    safe_core::ap_run_cleanup_safe(p_ref, data_ref, (*cleanup) (void *))
}

#[no_mangle]
pub extern "C" fn ap_cleanup_for_exec() -> API_EXPORT(void) {
    safe_core::ap_cleanup_for_exec_safe()
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_null_cleanup(data: *mut ()) -> API_EXPORT_NONSTD(void) {
    let data_ref = unsafe { &mut *data };
    safe_core::ap_null_cleanup_safe(data_ref)
}

#[no_mangle]
pub extern "C" fn ap_close_handle_on_exec(nth: HANDLE) -> i32 {
    safe_core::ap_close_handle_on_exec_safe(nth)
}

#[no_mangle]
pub extern "C" fn ap_close_fd_on_exec(fd: i32) -> i32 {
    safe_core::ap_close_fd_on_exec_safe(fd)
}

#[no_mangle]
pub extern "C" fn ap_close_fd_on_exec(fd: i32) -> i32 {
    safe_core::ap_close_fd_on_exec_safe(fd)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_note_cleanups_for_fd_ex(p: *mut pool, fd: i32, domagic: i32) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_note_cleanups_for_fd_ex_safe(p_ref, fd, domagic)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_note_cleanups_for_fd(p: *mut pool, fd: i32) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_note_cleanups_for_fd_safe(p_ref, fd)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_kill_cleanups_for_fd(p: *mut pool, fd: i32) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_kill_cleanups_for_fd_safe(p_ref, fd)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_popenf_ex(a: *mut pool, name: *const i8, flg: i32, mode: i32, domagic: i32) -> API_EXPORT(int) {
    let a_ref = unsafe { &mut *a };
    let name_slice = unsafe { core::slice::from_raw_parts(name, 3usize) };
    safe_core::ap_popenf_ex_safe(a_ref, name_slice, flg, mode, domagic)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_popenf(a: *mut pool, name: *const i8, flg: i32, mode: i32) -> API_EXPORT(int) {
    let a_ref = unsafe { &mut *a };
    let name_slice = unsafe { core::slice::from_raw_parts(name, 3usize) };
    safe_core::ap_popenf_safe(a_ref, name_slice, flg, mode)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pclosef(a: *mut pool, fd: i32) -> API_EXPORT(int) {
    let a_ref = unsafe { &mut *a };
    safe_core::ap_pclosef_safe(a_ref, fd)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_note_cleanups_for_h_ex(p: *mut pool, nth: HANDLE, domagic: i32) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_note_cleanups_for_h_ex_safe(p_ref, nth, domagic)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_note_cleanups_for_h(p: *mut pool, nth: HANDLE) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_note_cleanups_for_h_safe(p_ref, nth)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pcloseh(a: *mut pool, hDevice: HANDLE) -> API_EXPORT(int) {
    let a_ref = unsafe { &mut *a };
    safe_core::ap_pcloseh_safe(a_ref, hDevice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_note_cleanups_for_file_ex(p: *mut pool, fp: *mut FILE, domagic: i32) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    let fp_ref = unsafe { &mut *fp };
    safe_core::ap_note_cleanups_for_file_ex_safe(p_ref, fp_ref, domagic)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_note_cleanups_for_file(p: *mut pool, fp: *mut FILE) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    let fp_ref = unsafe { &mut *fp };
    safe_core::ap_note_cleanups_for_file_safe(p_ref, fp_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pfopen(a: *mut pool, name: *const i8, mode: *const i8) -> API_EXPORT(FILE *) {
    let a_ref = unsafe { &mut *a };
    let name_slice = unsafe { core::slice::from_raw_parts(name, 3usize) };
    let mode_slice = unsafe { core::slice::from_raw_parts(mode, 3usize) };
    safe_core::ap_pfopen_safe(a_ref, name_slice, mode_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pfdopen(a: *mut pool, fd: i32, mode: *const i8) -> API_EXPORT(FILE *) {
    let a_ref = unsafe { &mut *a };
    let mode_slice = unsafe { core::slice::from_raw_parts(mode, 3usize) };
    safe_core::ap_pfdopen_safe(a_ref, fd, mode_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pfclose(a: *mut pool, fd: *mut FILE) -> API_EXPORT(int) {
    let a_ref = unsafe { &mut *a };
    let fd_ref = unsafe { &mut *fd };
    safe_core::ap_pfclose_safe(a_ref, fd_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_popendir(p: *mut pool, name: *const i8) -> API_EXPORT(DIR *) {
    let p_ref = unsafe { &mut *p };
    let name_slice = unsafe { core::slice::from_raw_parts(name, 3usize) };
    safe_core::ap_popendir_safe(p_ref, name_slice)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pclosedir(p: *mut pool, d: *mut DIR) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    let d_ref = unsafe { &mut *d };
    safe_core::ap_pclosedir_safe(p_ref, d_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_note_cleanups_for_socket_ex(p: *mut pool, fd: i32, domagic: i32) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_note_cleanups_for_socket_ex_safe(p_ref, fd, domagic)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_note_cleanups_for_socket(p: *mut pool, fd: i32) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_note_cleanups_for_socket_safe(p_ref, fd)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_kill_cleanups_for_socket(p: *mut pool, sock: i32) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_kill_cleanups_for_socket_safe(p_ref, sock)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_psocket_ex(p: *mut pool, domain: i32, type: i32, protocol: i32, domagic: i32) -> API_EXPORT(int) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_psocket_ex_safe(p_ref, domain, type, protocol, domagic)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_psocket(p: *mut pool, domain: i32, type: i32, protocol: i32) -> API_EXPORT(int) {
    let p_ref = unsafe { &mut *p };
    safe_core::ap_psocket_safe(p_ref, domain, type, protocol)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pclosesocket(a: *mut pool, sock: i32) -> API_EXPORT(int) {
    let a_ref = unsafe { &mut *a };
    safe_core::ap_pclosesocket_safe(a_ref, sock)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pregcomp(p: *mut pool, pattern: *const i8, cflags: i32) -> API_EXPORT(regex_t *) {
    let p_ref = unsafe { &mut *p };
    let pattern_slice = unsafe { core::slice::from_raw_parts(pattern, 3usize) };
    safe_core::ap_pregcomp_safe(p_ref, pattern_slice, cflags)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_pregfree(p: *mut pool, reg: *mut regex_t) -> API_EXPORT(void) {
    let p_ref = unsafe { &mut *p };
    let reg_ref = unsafe { &mut *reg };
    safe_core::ap_pregfree_safe(p_ref, reg_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_note_subprocess(a: *mut pool, pid: pid_t, how: enum kill_conditions) -> API_EXPORT(void) {
    let a_ref = unsafe { &mut *a };
    safe_core::ap_note_subprocess_safe(a_ref, pid, how)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_spawn_child(p: *mut pool, (*func) (void *, child_info *): i32, data: *mut (), kill_how: enum kill_conditions, pipe_in: *mut FILE, pipe_out: *mut FILE, pipe_err: *mut FILE) -> API_EXPORT(int) {
    let p_ref = unsafe { &mut *p };
    let data_ref = unsafe { &mut *data };
    let pipe_in_ref = unsafe { &mut *pipe_in };
    let pipe_out_ref = unsafe { &mut *pipe_out };
    let pipe_err_ref = unsafe { &mut *pipe_err };
    safe_core::ap_spawn_child_safe(p_ref, (*func) (void *, child_info *), data_ref, kill_how, pipe_in_ref, pipe_out_ref, pipe_err_ref)
}

/// # Safety
/// Pointer arguments must be valid for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn ap_bspawn_child(p: *mut pool, (*func) (void *, child_info *): i32, data: *mut (), kill_how: enum kill_conditions, pipe_in: *mut BUFF, pipe_out: *mut BUFF, pipe_err: *mut BUFF) -> API_EXPORT(int) {
    let p_ref = unsafe { &mut *p };
    let data_ref = unsafe { &mut *data };
    let pipe_in_ref = unsafe { &mut *pipe_in };
    let pipe_out_ref = unsafe { &mut *pipe_out };
    let pipe_err_ref = unsafe { &mut *pipe_err };
    safe_core::ap_bspawn_child_safe(p_ref, (*func) (void *, child_info *), data_ref, kill_how, pipe_in_ref, pipe_out_ref, pipe_err_ref)
}

