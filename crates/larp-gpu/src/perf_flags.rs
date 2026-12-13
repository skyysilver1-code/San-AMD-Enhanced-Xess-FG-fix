//! Environment-variable feature flags for GPU CPU-overhead optimizations.
//! Every optimization defaults to ON; set `<FLAG>=0` or `<FLAG>=off` to
//! disable it for A/B testing without rebuilding.

use std::sync::OnceLock;

#[inline]
pub(crate) fn env_bool(cell: &OnceLock<bool>, var: &str, label: &str) -> bool {
    *cell.get_or_init(|| {
        let on = std::env::var_os(var)
            .is_none_or(|v| v != "0" && !v.eq_ignore_ascii_case("off"));
        tracing::info!(on, "perf: {label} ({var})");
        on
    })
}

/// [`env_bool`] for a switch that is off unless set to `1` / `on`.
pub(crate) fn env_opt_in(cell: &OnceLock<bool>, var: &str, label: &str) -> bool {
    *cell.get_or_init(|| {
        let on = std::env::var_os(var).is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true"));
        tracing::info!(on, "perf: {label} ({var}, opt-in)");
        on
    })
}

#[inline]
pub(crate) fn fast_heap_tables() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_FAST_HEAP_TABLES", "fast heap table cache")
}

#[inline]
pub(crate) fn opt_copy_batch() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_COPY_BATCH", "copy-upload batching & coalescing")
}

#[inline]
pub(crate) fn opt_view_mirror() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_VIEW_MIRROR", "descriptor view mirror fast path")
}

#[inline]
pub(crate) fn opt_list_reuse() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_OPT_LIST_REUSE", "command-list reset/recycle fast path")
}

#[inline]
pub(crate) fn opt_release_held() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_OPT_RELEASE_HELD",
        "non-blocking release_held + bounded COM reaper",
    )
}

#[inline]
pub(crate) fn opt_copy_on_graphics() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var_os("LARP_COPY_ON_GRAPHICS")
            .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("on"));
        tracing::info!(
            on,
            "perf: inline buffer uploads on graphics queue (LARP_COPY_ON_GRAPHICS)"
        );
        on
    })
}

#[inline]
pub(crate) fn opt_skip_empty_lists() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var_os("LARP_SKIP_EMPTY_LISTS")
            .or_else(|| std::env::var_os("LARP_OPT_SKIP_UNTOUCHED_LISTS"))
            .is_none_or(|v| {
                let s = v.to_string_lossy();
                !matches!(s.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no")
            });
        tracing::info!(
            on,
            "perf: skip submitting untouched empty command lists (LARP_SKIP_EMPTY_LISTS)"
        );
        on
    })
}

#[inline]
pub(crate) fn root_share() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_ROOT_SHARE", "share host root signatures by serialized blob")
}

#[inline]
pub(crate) fn draw_dedup() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_DRAW_DEDUP", "draw state, root-constant delta, and refresh deduplication")
}

#[inline]
pub(crate) fn picks_same() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_PICKS_SAME", "leave unchanged buffer-view picks in place")
}

#[inline]
pub(crate) fn bind_fast() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_BIND_FAST", "per-list pipeline note and COM-keep deduplication")
}

#[inline]
pub(crate) fn heap_pass_claim() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_HEAP_PASS_CLAIM",
        "atomic heap-pass frame claim before HEAP_PICKS lock (#5664)",
    )
}

#[inline]
pub(crate) fn wddm_batch() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_WDDM_BATCH",
        "batch graphics prelude lists into ExecuteCommandLists (Loom C63)",
    )
}

#[inline]
pub(crate) fn upload_pool() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_UPLOAD_POOL",
        "per-bucket pooled upload arenas (Loom C60)",
    )
}

#[inline]
pub(crate) fn rt_live_cache() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_RT_LIVE_CACHE",
        "cached GPU_UPLOAD LiveBuffer for RT bottom-level tables (Wave 15G-57)",
    )
}

#[inline]
pub(crate) fn rt_parallel_blas() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_RT_PARALLEL_BLAS",
        "parallel BLAS/TLAS batches & deferred RT barriers (Loom C50A/C66/C67A)",
    )
}

#[inline]
pub(crate) fn deep_barriers() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_DEEP_BARRIERS",
        "narrowed Enhanced Barriers sync/access scopes (Loom C51/C67B)",
    )
}

#[inline]
pub(crate) fn copy_batch_barriers() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_COPY_BATCH_BARRIERS",
        "collapsed copy-after batch barriers (Loom C56)",
    )
}

#[inline]
pub(crate) fn smart_split() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_SMART_SPLIT",
        "resolution-aware indirect split & clamp elision (Loom C53)",
    )
}

#[inline]
pub(crate) fn rt_fast_read() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_RT_FAST_READ",
        "VEH-protected in-place reads for RT build descriptors & packed indices",
    )
}

#[inline]
pub(crate) fn rt_transient_pool() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_RT_TRANSIENT_POOL",
        "pooled transient UAV buffers for RT instances, decodes & scratch",
    )
}

#[inline]
pub(crate) fn rt_live_chunked() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_RT_LIVE_CHUNKED",
        "incremental 4 MiB bucketed RT Live BLAS snapshot table",
    )
}

#[inline]
pub(crate) fn barriers_sorted_rt() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(
        &ON,
        "LARP_BARRIERS_SORTED_RT",
        "sorted/coalesced O(M log K) RT range overlap tracking",
    )
}

/// Texture events' upload arenas (`crate::texevents`): one thread makes the
/// next arena while the others wait for it, arenas made and not needed are
/// kept as spares, and the next is made in the background once the current
/// one is half cut (`LARP_UPLOAD_ARENA_SHARED`, default on). Off: every
/// thread short of room makes an arena of its own and all but one are let go.
#[inline]
pub(crate) fn upload_arena_shared() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_opt_in(&ON, "LARP_UPLOAD_ARENA_SHARED", "shared texture upload arenas")
}

/// Heaps of placed buffers (`crate::heaps`): one thread at a time makes a
/// heap of a kind and the others short of room wait for it, up to 2 s
/// (`LARP_HEAP_GROW_ONE`, default on).
#[inline]
pub(crate) fn heap_grow_one() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_opt_in(&ON, "LARP_HEAP_GROW_ONE", "one heap creation per kind at a time")
}

/// Read-only title textures committed not resident and made resident by the
/// paging queue, the host queues waiting for it (`crate::residency`).
/// Opt-in (`LARP_ASYNC_RESIDENT=1`): tested by its author on NVIDIA only, and
/// on an RX 7900 GRE it was on when the device was removed by a page fault
/// with no list on the copy queue, the queue that uploads into those textures.
#[inline]
pub(crate) fn async_resident() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = matches!(
            std::env::var("LARP_ASYNC_RESIDENT").ok().as_deref().map(str::trim),
            Some("1" | "true" | "on" | "yes")
        );
        tracing::info!("perf: asynchronous residency of new read-only textures (LARP_ASYNC_RESIDENT, opt-in) on={on}");
        on
    })
}

/// Up to 4 empty upload heaps (512 MiB) kept instead of 1, so a burst does
/// not make them again (`LARP_UPLOAD_HEAP_RETAIN`, default on).
#[inline]
pub(crate) fn upload_heap_retain() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_opt_in(&ON, "LARP_UPLOAD_HEAP_RETAIN", "empty upload heaps kept (up to 4)")
}

/// The next texture-upload arena is asked for at a quarter of the current
/// one's use instead of half, and spares are topped up to 2
/// (`LARP_UPLOAD_ARENA_AHEAD`, default on).
#[inline]
pub(crate) fn upload_arena_ahead() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_opt_in(&ON, "LARP_UPLOAD_ARENA_AHEAD", "upload arenas asked for earlier, spares topped up")
}

#[cfg(test)]
mod tests {
    use super::flag_on;
    use std::ffi::OsStr;

    #[test]
    fn unset_or_other_values_leave_the_optimization_on() {
        assert!(flag_on(None));
        assert!(flag_on(Some(OsStr::new("1"))));
        assert!(flag_on(Some(OsStr::new("on"))));
        assert!(flag_on(Some(OsStr::new(""))));
    }

    #[test]
    fn zero_or_off_turn_it_off_even_with_spaces() {
        for v in ["0", "off", "OFF", "Off", "0 ", " 0", "off ", "\t0\r\n"] {
            assert!(
                !flag_on(Some(OsStr::new(v))),
                "{v:?} should turn the flag off"
            );
        }
    }
}

/// Buffer objects' uploaded copies are pieces of the layer's card heaps
/// instead of committed buffers of their own (larpcity/larp#5119, the ADS
/// hitch of larpcity/larp#3919). Default on; `LARP_UPLOADED_PLACED=0`
/// commits every copy, as before.
#[inline]
pub(crate) fn uploaded_placed() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    env_bool(&ON, "LARP_UPLOADED_PLACED", "uploaded copies placed in card heaps (#5119)")
}
