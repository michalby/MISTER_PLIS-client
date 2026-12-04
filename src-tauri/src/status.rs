//! The line under the tray icon, from MISTER PLIS's `/api/client/status` (docs/CLIENT.md in mister-plis). Fields
//! an older MISTER PLIS doesn't send yet (`queued`, `offline`, `offline_why`, `conflicts`) are read as absent. On its
//! own (`"role": "standalone"`) there is no lab server: the line is about the reagents' and consumables' sync with
//! GitHub.

use serde_json::Value;

fn count(st: &Value, key: &str) -> Option<u64> {
    st.get(key).and_then(Value::as_u64)
}

fn text<'a>(st: &'a Value, key: &str) -> &'a str {
    st.get(key).and_then(Value::as_str).unwrap_or("").trim()
}

/// Everything on this computer that waits for the lab's server: `queued` (jobs, labels, reagent changes…), or, from
/// an older MISTER PLIS without it, the jobs and labels it does count.
pub fn waiting(st: &Value) -> u64 {
    let old = count(st, "to_send").unwrap_or(0) + count(st, "waiting").unwrap_or(0) + count(st, "labels").unwrap_or(0);
    count(st, "queued").map_or(old, |q| q.max(old))
}

/// Whether the last sync couldn't reach the lab's server (away from the lab's network): not an error, everything is
/// kept. An older MISTER PLIS without `offline` says it only in `last_error`.
pub fn offline(st: &Value) -> bool {
    match st.get("offline").and_then(Value::as_bool) {
        Some(o) => o || !text(st, "offline_why").is_empty(),
        None => text(st, "last_error").starts_with("The lab's server can't be reached"),
    }
}

/// "MISTER PLIS — 3 waiting to be sent", "… — away from the lab's server; everything is kept and sent later",
/// "… — 2 changes need a look", "… — sync stopped: <why>" (an error that isn't the network, e.g. an update needed).
pub fn line(st: &Value) -> String {
    if text(st, "role") == "standalone" {
        return standalone_line(st);
    }
    let mut line = String::from("MISTER PLIS");
    if !st.get("paired").and_then(Value::as_bool).unwrap_or(false) {
        line.push_str(" — not connected to a lab server");
        return line;
    }
    let mut parts: Vec<String> = Vec::new();
    let conflicts = count(st, "conflicts").unwrap_or(0);
    if conflicts > 0 {
        parts.push(if conflicts == 1 { "1 change needs a look".into() } else { format!("{conflicts} changes need a look") });
    }
    let n = waiting(st);
    let error = text(st, "last_error");
    if offline(st) {
        parts.push(if n > 0 {
            format!("away from the lab's server; {n} kept here and sent later")
        } else {
            "away from the lab's server; everything is kept and sent later".into()
        });
    } else {
        if !error.is_empty() {
            parts.push(format!("sync stopped: {}", first_line(error)));
        }
        if n > 0 {
            parts.push(format!("{n} waiting to be sent"));
        }
    }
    if parts.is_empty() {
        parts.push("everything synced".into());
    }
    line.push_str(" — ");
    line.push_str(&parts.join("; "));
    line
}

fn first_line(error: &str) -> String {
    let first = error.lines().next().unwrap_or("");
    let short: String = first.chars().take(80).collect();
    let more = if short.chars().count() < first.chars().count() { "…" } else { "" };
    format!("{short}{more}")
}

/// On its own: "MISTER PLIS — everything is on GitHub", "… — 3 changes wait for GitHub", "… — GitHub can't be
/// reached: <why>", "… — sync with GitHub stopped: <why>"; only "… — standalone" while GitHub isn't set up (no
/// sync yet, no error).
fn standalone_line(st: &Value) -> String {
    let mut parts: Vec<String> = Vec::new();
    let conflicts = count(st, "conflicts").unwrap_or(0);
    if conflicts > 0 {
        parts.push(if conflicts == 1 { "1 change needs a look".into() } else { format!("{conflicts} changes need a look") });
    }
    let n = waiting(st);
    let error = text(st, "last_error");
    let never = st.get("last_sync").filter(|v| !v.is_null()).is_none();
    if offline(st) {
        let why = text(st, "offline_why");
        parts.push(if why.is_empty() { "GitHub can't be reached".into() } else { format!("GitHub can't be reached: {}", first_line(why)) });
    } else if !error.is_empty() {
        parts.push(format!("sync with GitHub stopped: {}", first_line(error)));
    } else if never && parts.is_empty() {
        return "MISTER PLIS — standalone".into();
    }
    if n > 0 {
        parts.push(if n == 1 { "1 change waits for GitHub".into() } else { format!("{n} changes wait for GitHub") });
    }
    if parts.is_empty() {
        parts.push("everything is on GitHub".into());
    }
    format!("MISTER PLIS — {}", parts.join("; "))
}

/// The notifications MISTER PLIS gives the app (`/api/client/notifications`, from 0.42.0): (title, text) for each,
/// oldest first; "MISTER PLIS" for one without a title.
pub fn notifications(v: &Value) -> Vec<(String, String)> {
    v.get("items")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .map(|i| {
                    let title = text(i, "title");
                    (if title.is_empty() { "MISTER PLIS" } else { title }.to_string(), text(i, "body").to_string())
                })
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn not_paired() {
        assert_eq!(line(&json!({"paired": false})), "MISTER PLIS — not connected to a lab server");
    }

    #[test]
    fn synced() {
        assert_eq!(line(&json!({"paired": true, "to_send": 0, "waiting": 0, "last_error": ""})), "MISTER PLIS — everything synced");
    }

    #[test]
    fn queued_counts_labels_and_changes() {
        let st = json!({"paired": true, "to_send": 0, "waiting": 0, "labels": 1, "queued": 3, "last_error": "", "offline": false});
        assert_eq!(line(&st), "MISTER PLIS — 3 waiting to be sent");
    }

    #[test]
    fn older_server_without_queued() {
        assert_eq!(waiting(&json!({"to_send": 2, "waiting": 1})), 3);
    }

    #[test]
    fn offline_is_calm() {
        let st = json!({"paired": true, "queued": 2, "offline": true, "offline_why": "timed out",
                        "last_error": "The lab's server can't be reached: timed out"});
        assert_eq!(line(&st), "MISTER PLIS — away from the lab's server; 2 kept here and sent later");
        let old = json!({"paired": true, "last_error": "The lab's server can't be reached: timed out"});
        assert_eq!(line(&old), "MISTER PLIS — away from the lab's server; everything is kept and sent later");
    }

    #[test]
    fn other_error_is_not_offline() {
        let st = json!({"paired": true, "offline": false, "offline_why": "",
                        "last_error": "The lab's server runs a newer MISTER PLIS: update needed"});
        assert_eq!(line(&st), "MISTER PLIS — sync stopped: The lab's server runs a newer MISTER PLIS: update needed");
    }

    #[test]
    fn notifications_from_mister_plis() {
        let v = json!({"items": [{"id": 3, "title": "Back from the lab's server: Toy", "body": "done"}, {"id": 4, "title": "", "body": "x"}]});
        assert_eq!(notifications(&v), vec![("Back from the lab's server: Toy".to_string(), "done".to_string()),
                                           ("MISTER PLIS".to_string(), "x".to_string())]);
        assert!(notifications(&json!({})).is_empty());
    }

    #[test]
    fn conflicts_first() {
        let st = json!({"paired": true, "queued": 1, "conflicts": 2, "last_error": "", "offline": false});
        assert_eq!(line(&st), "MISTER PLIS — 2 changes need a look; 1 waiting to be sent");
    }

    #[test]
    fn standalone_is_about_github() {
        let base = json!({"role": "standalone", "paired": false, "last_sync": 1793900000, "last_error": "", "offline": false,
                          "offline_why": "", "queued": 0, "waiting": 0, "labels": 0, "conflicts": 0});
        assert_eq!(line(&base), "MISTER PLIS — everything is on GitHub");
        let mut st = base.clone();
        st["queued"] = json!(3);
        assert_eq!(line(&st), "MISTER PLIS — 3 changes wait for GitHub");
        st["offline"] = json!(true);
        st["offline_why"] = json!("timed out");
        assert_eq!(line(&st), "MISTER PLIS — GitHub can't be reached: timed out; 3 changes wait for GitHub");
        let mut st = base.clone();
        st["last_error"] = json!("the token was refused");
        assert_eq!(line(&st), "MISTER PLIS — sync with GitHub stopped: the token was refused");
        let mut st = base.clone();
        st["last_sync"] = json!(null);
        assert_eq!(line(&st), "MISTER PLIS — standalone");
    }
}
