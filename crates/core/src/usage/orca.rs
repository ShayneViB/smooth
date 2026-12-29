//! Local Orca usage history v1. Only anonymous plans cross this boundary.
use super::{Plan, Window};
use serde_json::Value;
use std::collections::BTreeMap;

pub const MAX_BYTES: usize = 2 * 1024 * 1024;
const MAX_SERIES: usize = 128;
const MAX_POINTS: usize = 400;

fn family(key: &str) -> &str {
    match key {
        "session" | "weekly" | "monthly" | "5h" | "7d" => "",
        _ => key.rsplit_once('-').filter(|(_, suffix)| matches!(*suffix, "session" | "weekly" | "monthly" | "5h" | "7d")).map_or(key, |(pool, _)| pool),
    }
}

// Only provider and window identifiers may contribute to display names.
fn identifier(s: &str) -> bool {
    (1..=128).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
}

// A stable local preference key. Include the pool so two allowances never share a seat or alert.
fn id(provider: &str, account: &str, pool: &str) -> String {
    let hash = account.bytes().chain([0]).chain(pool.bytes()).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    format!("orca:{provider}:{hash:016x}")
}

fn sample(point: &Value, now: i64) -> Option<(i64, f32, i64)> {
    let [at, value, reset] = point.as_array()?.as_slice() else { return None };
    let at = at.as_i64()?;
    let value = value.as_f64()?;
    if at <= 0 || at > now || !(0.0..=100.0).contains(&value) {
        return None;
    }
    let reset = if reset.is_null() { 0 } else { reset.as_i64().filter(|s| (1..=99_999_999_999).contains(s))? };
    Some((at, value as f32, reset))
}

fn window(series: &Value, now: i64) -> Option<Window> {
    let length = series.get("windowMinutes")?.as_i64()?.checked_mul(60)?;
    let points = series.get("points")?.as_array()?;
    if length <= 0 || points.len() > MAX_POINTS {
        return None;
    }
    // max_by_key keeps the last tie. Check expiry only after selection: an older point cannot revive a reset window.
    let (at, used, resets_at) = points.iter().filter_map(|v| sample(v, now)).max_by_key(|p| p.0)?;
    Window { label: String::new(), used, length, resets_at, sampled_at: Some(at) }.current(now)
}

pub fn plans(json: &str, now: i64) -> Vec<Plan> {
    if json.len() > MAX_BYTES {
        return vec![];
    }
    let Ok(root) = serde_json::from_str::<Value>(json) else { return vec![] };
    let Some(series) = root.get("series").and_then(Value::as_object) else { return vec![] };
    if root.get("version").and_then(Value::as_u64) != Some(1) || series.len() > MAX_SERIES {
        return vec![];
    }
    let mut groups = BTreeMap::new();
    for (key, data) in series {
        let mut parts = key.split('|');
        let (Some("local"), Some(provider), Some(account), Some(bucket), None) = (parts.next(), parts.next(), parts.next(), parts.next(), parts.next()) else { continue };
        if account.trim().is_empty() || !identifier(provider) || !identifier(bucket) || ["workbuddy", "magpie"].iter().any(|s| provider.eq_ignore_ascii_case(s)) {
            continue;
        }
        let provider = if provider.eq_ignore_ascii_case("codex") { "codex" } else { provider };
        let Some(w) = window(data, now) else { continue };
        let pool = family(bucket);
        groups.entry((provider, account, pool)).or_insert_with(Vec::new).push(w);
    }
    groups
        .into_iter()
        .map(|((provider, account, pool), mut windows)| {
            windows.sort_by_key(|w| w.length);
            let seen = windows.iter().filter_map(|w| w.sampled_at).min().unwrap_or_default();
            let maker = crate::i18n::capital(provider);
            let name = if pool.is_empty() { maker.clone() } else { crate::i18n::capital(pool) };
            Plan { id: id(provider, account, pool), name, maker: format!("Orca · {maker}"), windows, seen, spare: 0 }
        })
        .collect()
}

pub fn needs_native_codex(enabled: bool, orca: &[Plan]) -> bool {
    enabled && !orca.iter().any(|p| p.id.starts_with("orca:codex:"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Ai, Number};
    use serde_json::json;

    fn one(key: &str, minutes: i64, points: Value, now: i64) -> Vec<Plan> {
        plans(&json!({"version":1,"series":{(key):{"windowMinutes":minutes,"points":points}}}).to_string(), now)
    }
    const KEY: &str = "local|codex|test-only|session";

    #[test]
    fn groups_windows_and_redacts_account() {
        let input = json!({"version":1, "series":{
            (KEY):{"windowMinutes":300,"points":[[80,1,300],[89,97,200],[88,3,300],[89,2.5,250]]},
            "local|codex|test-only|weekly":{"windowMinutes":10080,"points":[[90,0,null]]},
            "local|antigravity|test-only|gemini-weekly":{"windowMinutes":10080,"points":[[92,48,500]]},
            "local|antigravity|test-only|gemini-5h":{"windowMinutes":300,"points":[[92,50,120]]}
        }})
        .to_string();
        let accounts = plans(&input, 100);
        assert_eq!(accounts.len(), 2);
        let (gemini, codex) = (&accounts[0], &accounts[1]);
        assert_eq!((gemini.name.as_str(), gemini.maker.as_str()), ("Gemini", "Orca · Antigravity"));
        assert_eq!((codex.name.as_str(), codex.maker.as_str()), ("Codex", "Orca · Codex"));
        assert_eq!((codex.windows.len(), gemini.windows.len()), (2, 2));
        assert_eq!((codex.windows[0].length, codex.windows[1].length), (18000, 604800));
        assert_eq!((codex.windows[0].used, codex.windows[0].resets_at, codex.windows[1].resets_at), (2.5, 250, 0));
        assert!(!format!("{accounts:?}").contains("test-only"));
        assert_eq!(codex.id, one(KEY, 300, json!([[92, 20, null]]), 100)[0].id);
        assert_ne!(codex.id, one("local|codex|another|session", 300, json!([[92, 20, null]]), 100)[0].id);
        assert_ne!(codex.id, one("local|codex|test-only|other-5h", 300, json!([[92, 20, null]]), 100)[0].id);
        assert!(!needs_native_codex(true, &accounts));
        assert!(needs_native_codex(true, &accounts[..1]));
        assert!(needs_native_codex(true, &[]));
        assert!(!needs_native_codex(false, &[]));
        assert_eq!(gemini.main(Number::Fullest, 119).unwrap().used, 50.0);
        assert_eq!(gemini.main(Number::Fullest, 120).unwrap().used, 48.0);
        assert!(gemini.main(Number::Week, 500).is_none());
        assert!(super::super::seats(&Ai::default(), &accounts[..1], 500).is_empty());
    }

    #[test]
    fn expiry_and_source_changes_clear_notification_baselines() {
        let mut history = super::super::Readings::default();
        let cfg = Ai::default();
        let low = one(KEY, 300, json!([[100, 5, 1000]]), 100);
        let high = one("local|Codex|test-only|session", 300, json!([[110, 96, 1000]]), 110);
        assert_eq!(low[0].id, high[0].id);
        assert!(!needs_native_codex(true, &high));
        assert!(history.update(&cfg, &low, 100).is_empty());
        history.clear_orca();
        assert!(history.update(&cfg, &high, 110).is_empty());
        let reset = one(KEY, 300, json!([[1000, 1, 2000]]), 1000);
        assert!(history.update(&cfg, &reset, 1000).is_empty());
        assert!(needs_native_codex(true, &one(KEY, 300, json!([[110, 96, 1000]]), 1000)));
        let no_reset = one(KEY, i64::MAX / 60, json!([[1100, 55, null]]), 1100);
        assert_eq!(no_reset[0].windows[0].runs_out(1100), None);
    }

    #[test]
    fn old_points_do_not_turn_into_fresh_allowances() {
        let plan = one(KEY, 300, json!([[50, 1, 9000], [100, 95, 8000]]), 100);
        let w = &plan[0].windows[0];
        assert!(!w.stale(1900));
        assert!(w.runs_out(1900).is_some());
        assert!(w.stale(1901));
        assert!(w.runs_out(1901).is_none());
        assert_eq!(w.current(7999).unwrap().used, 95.0);
        assert!(w.current(8000).is_none());
        assert!(one(KEY, 300, json!([[50, 1, 9000], [100, 95, 8000]]), 8000).is_empty());
        assert!(one(KEY, 1, json!([[100, 100, null]]), 160).is_empty());
        assert_eq!(one(KEY, 1, json!([[100, 100, null]]), 159).len(), 1);
    }

    #[test]
    fn notifications_require_a_continuous_fresh_source() {
        let mut history = super::super::Readings::default();
        let cfg = Ai::default();
        let low = one(KEY, 300, json!([[100, 20, 7000]]), 100);
        let high = one(KEY, 300, json!([[101, 95, 7000]]), 101);
        assert!(history.update(&cfg, &low, 100).is_empty());
        assert_eq!(history.update(&cfg, &high, 101).len(), 1);
        assert!(history.update(&cfg, &high, 1902).is_empty());
        assert!(history.update(&cfg, &one(KEY, 300, json!([[1903, 10, 7000]]), 1903), 1903).is_empty());
        history.clear_codex();
        let high = one(KEY, 300, json!([[1904, 96, 7000]]), 1904);
        assert!(history.update(&cfg, &high, 1904).is_empty());
        assert!(history.update(&cfg, &high, 7000).is_empty());
    }

    #[test]
    fn only_the_last_of_equal_timestamps_can_keep_codex_active() {
        let expired = one(KEY, 300, json!([[100, 12, 800], [100, 90, 200], [99, 70, 900]]), 200);
        assert!(expired.is_empty());
        assert!(needs_native_codex(true, &expired));
        let active = one(KEY, 300, json!([[100, 90, 200], [100, 12, 800]]), 200);
        assert!(!needs_native_codex(true, &active));
        assert_eq!(active[0].windows[0].used, 12.0);
    }

    #[test]
    fn email_and_metadata_never_become_plan_names_or_keys() {
        let source = json!({"version":1,"series":{
            "local|codex|demo@example.invalid|weekly":{"windowMinutes":10080,"points":[[80,1,300]],"displayName":"private-label"},
            "local|WorkBuddy|demo|weekly":{"windowMinutes":10080,"points":[[80,1,300]]},
            "local|MAGPIE|demo|weekly":{"windowMinutes":10080,"points":[[80,1,300]]}
        }});
        let plans = plans(&source.to_string(), 100);
        assert_eq!(plans.len(), 1);
        assert!(plans[0].id.strip_prefix("orca:codex:").is_some_and(|s| s.len() == 16 && s.bytes().all(|c| c.is_ascii_hexdigit())));
        let visible = format!("{plans:?}");
        assert!(!visible.contains("demo") && !visible.contains('@') && !visible.contains("private-label"));
    }

    #[test]
    fn ignores_malformed_remote_and_oversized_history() {
        for text in ["", "{", "null", "[]", "{}", r#"{"version":2,"series":{"local|codex|a|session":{"windowMinutes":300,"points":[[10,15,null]]}}}"#] {
            assert!(plans(text, 100).is_empty());
        }
        for key in [
            "remote|codex|a|session",
            "local||a|session",
            "local|codex||session",
            "local|codex|a|",
            "local|codex|a",
            "local|codex|a|b|c",
            "local|workbuddy|a|weekly",
            "local|Magpie|a|weekly",
            "local|codex|a|@-weekly",
            "local|@|a|weekly",
        ] {
            assert!(one(key, 1, json!([[90, 50, null]]), 100).is_empty());
        }
        for bad in
            [json!([]), json!([[90, 1]]), json!([[90, 1, null, 0]]), json!([[90, 101, null], [90, -1, null], [0, 0, 1], [101, 5, null], [90, 30, 0], [90, "NaN", null], [90, 5, 1777000000000i64]])]
        {
            assert!(one(KEY, 300, bad, 100).is_empty());
        }
        for bad in [0, -1, i64::MAX] {
            assert!(one(KEY, bad, json!([[90, 50, null]]), 100).is_empty());
        }
        let points = vec![json!([90, 50, null]); MAX_POINTS + 1];
        assert!(one(KEY, 1, json!(points), 100).is_empty());
        let mut series = serde_json::Map::new();
        for i in 0..=MAX_SERIES {
            series.insert(format!("local|codex|{i}|weekly"), json!({"windowMinutes":300,"points":[[90,50,null]]}));
        }
        assert!(plans(&json!({"version":1,"series":series}).to_string(), 100).is_empty());
        assert!(plans(&" ".repeat(MAX_BYTES + 1), 100).is_empty());
    }
}
