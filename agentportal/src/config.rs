//! Pairing config: which agent mask is bound to which local workspace.
//!
//! Stored as JSON in the per-user data dir, **outside** the repo
//! (`GSV_AGENTPORTAL_DATA_DIR` override, else `%APPDATA%\gsv-agentportal`
//! on Windows, `$XDG_DATA_HOME/gsv-agentportal` or
//! `~/.local/share/gsv-agentportal` elsewhere). The config never holds
//! tokens or secrets: OAuth tokens belong in the OS keychain (design only
//! in this band), the config only records the explicit local binding.
//!
//! Std-only scaffold: the JSON reader/writer below is deliberately small
//! and only round-trips this schema. Canon 2027: the first band with a
//! real wire format adopts Serde (RS27-5) and deletes this parser.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Agents the portal can pair. No API is invented for either: a binding is
/// a local, explicit, revocable record until a real connection exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Agent {
    Muse,
    Xbot,
}

impl Agent {
    pub fn parse(s: &str) -> Option<Agent> {
        match s.to_ascii_lowercase().as_str() {
            "muse" => Some(Agent::Muse),
            "xbot" => Some(Agent::Xbot),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Agent::Muse => "muse",
            Agent::Xbot => "xbot",
        }
    }

    /// Distinct identity mask per agent, so git/audit attribution can never
    /// confuse one paired agent with another or with the owner.
    pub fn identity_mask(&self) -> String {
        format!("{}@gsv-agentportal", self.as_str())
    }
}

impl fmt::Display for Agent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One explicit binding. `state` stays `bound-local-only` until a real
/// agent connection is proven; built is not connected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Binding {
    pub agent: Agent,
    pub identity_mask: String,
    pub workspace: String,
    pub repos: Vec<String>,
    pub bound_at_unix: u64,
    pub state: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    pub bindings: Vec<Binding>,
}

impl Config {
    pub fn binding(&self, agent: Agent) -> Option<&Binding> {
        self.bindings.iter().find(|b| b.agent == agent)
    }

    /// Bind (or re-bind) an agent to a named workspace scope. Re-binding
    /// replaces the previous scope for that agent only.
    pub fn bind(&mut self, agent: Agent, workspace: &str, repos: Vec<String>) -> Binding {
        let binding = Binding {
            agent,
            identity_mask: agent.identity_mask(),
            workspace: workspace.to_string(),
            repos,
            bound_at_unix: now_unix(),
            state: "bound-local-only".to_string(),
        };
        self.bindings.retain(|b| b.agent != agent);
        self.bindings.push(binding.clone());
        binding
    }

    /// Revoke a binding. Returns true if one existed.
    pub fn unbind(&mut self, agent: Agent) -> bool {
        let before = self.bindings.len();
        self.bindings.retain(|b| b.agent != agent);
        self.bindings.len() != before
    }

    pub fn to_json(&self) -> String {
        let mut out = String::from("{\n  \"version\": 1,\n  \"bindings\": [");
        for (i, b) in self.bindings.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let repos: Vec<String> = b.repos.iter().map(|r| json_string(r)).collect();
            out.push_str(&format!(
                "\n    {{\"agent\": {}, \"identity_mask\": {}, \"workspace\": {}, \
                 \"repos\": [{}], \"bound_at_unix\": {}, \"state\": {}}}",
                json_string(b.agent.as_str()),
                json_string(&b.identity_mask),
                json_string(&b.workspace),
                repos.join(", "),
                b.bound_at_unix,
                json_string(&b.state),
            ));
        }
        if !self.bindings.is_empty() {
            out.push_str("\n  ");
        }
        out.push_str("]\n}\n");
        out
    }

    /// Parse the schema `to_json` writes. Unknown/missing fields are an
    /// error, not a silent default: a corrupt pairing record must surface.
    pub fn from_json(text: &str) -> Result<Config, String> {
        let mut config = Config::default();
        // Split binding objects by the "agent" key; each chunk carries the
        // rest of that binding's fields.
        for chunk in text.split("\"agent\"").skip(1) {
            let agent_raw = json_string_field(chunk, "")?;
            let agent = Agent::parse(&agent_raw)
                .ok_or_else(|| format!("unknown agent in config: {agent_raw}"))?;
            config.bindings.push(Binding {
                agent,
                identity_mask: json_string_field(chunk, "\"identity_mask\"")?,
                workspace: json_string_field(chunk, "\"workspace\"")?,
                repos: json_string_array_field(chunk, "\"repos\"")?,
                bound_at_unix: json_u64_field(chunk, "\"bound_at_unix\"")?,
                state: json_string_field(chunk, "\"state\"")?,
            });
        }
        Ok(config)
    }

    pub fn load(path: &Path) -> Result<Config, String> {
        match fs::read_to_string(path) {
            Ok(text) => Config::from_json(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
            Err(e) => Err(format!("read {}: {e}", path.display())),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        fs::write(path, self.to_json()).map_err(|e| format!("write {}: {e}", path.display()))
    }
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Per-user data dir, outside any repo. Env override wins (tests, owner
/// choice); then the platform convention.
pub fn data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("GSV_AGENTPORTAL_DATA_DIR") {
        if !dir.is_empty() {
            return PathBuf::from(dir);
        }
    }
    #[cfg(windows)]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("gsv-agentportal");
        }
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("gsv-agentportal");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
        .join(".local")
        .join("share")
        .join("gsv-agentportal")
}

pub fn config_path() -> PathBuf {
    data_dir().join("config.json")
}

pub fn audit_path() -> PathBuf {
    data_dir().join("audit.log")
}

/// JSON string literal with the escapes this schema needs (paths on
/// Windows carry backslashes, so `\\` handling is load-bearing).
pub fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Read one JSON string starting at the first `"` in `text`.
fn read_json_string(text: &str) -> Result<(String, &str), String> {
    let start = text
        .find('"')
        .ok_or_else(|| "expected JSON string".to_string())?;
    let mut chars = text[start + 1..].char_indices();
    let mut out = String::new();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Ok((out, &text[start + 1 + i + 1..])),
            '\\' => match chars.next() {
                Some((_, '"')) => out.push('"'),
                Some((_, '\\')) => out.push('\\'),
                Some((_, '/')) => out.push('/'),
                Some((_, 'n')) => out.push('\n'),
                Some((_, 'r')) => out.push('\r'),
                Some((_, 't')) => out.push('\t'),
                Some((_, 'u')) => {
                    let hex: String = chars.by_ref().take(4).map(|(_, c)| c).collect();
                    let code =
                        u32::from_str_radix(&hex, 16).map_err(|_| "bad \\u escape".to_string())?;
                    out.push(char::from_u32(code).ok_or("bad \\u codepoint")?);
                }
                _ => return Err("bad JSON escape".to_string()),
            },
            c => out.push(c),
        }
    }
    Err("unterminated JSON string".to_string())
}

/// Value of `"key": "..."` in `chunk`; empty key = first string in chunk.
fn json_string_field(chunk: &str, key: &str) -> Result<String, String> {
    let after = if key.is_empty() {
        chunk
    } else {
        let pos = chunk
            .find(key)
            .ok_or_else(|| format!("missing field {key}"))?;
        &chunk[pos + key.len()..]
    };
    let colon = after
        .find(':')
        .ok_or_else(|| format!("missing ':' after {key}"))?;
    Ok(read_json_string(&after[colon + 1..])?.0)
}

fn json_string_array_field(chunk: &str, key: &str) -> Result<Vec<String>, String> {
    let pos = chunk
        .find(key)
        .ok_or_else(|| format!("missing field {key}"))?;
    let after = &chunk[pos + key.len()..];
    let open = after.find('[').ok_or("missing '[' for repos")?;
    let close = after[open..].find(']').ok_or("missing ']' for repos")?;
    let mut rest = &after[open + 1..open + close];
    let mut items = Vec::new();
    while rest.contains('"') {
        let (item, tail) = read_json_string(rest)?;
        items.push(item);
        rest = tail;
    }
    Ok(items)
}

fn json_u64_field(chunk: &str, key: &str) -> Result<u64, String> {
    let pos = chunk
        .find(key)
        .ok_or_else(|| format!("missing field {key}"))?;
    let after = &chunk[pos + key.len()..];
    let digits: String = after
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits
        .parse::<u64>()
        .map_err(|_| format!("bad number for {key}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agent_parse_and_mask() {
        assert_eq!(Agent::parse("Muse"), Some(Agent::Muse));
        assert_eq!(Agent::parse("XBOT"), Some(Agent::Xbot));
        assert_eq!(Agent::parse("gpt"), None);
        assert_ne!(
            Agent::Muse.identity_mask(),
            Agent::Xbot.identity_mask(),
            "each agent gets a distinct identity mask"
        );
    }

    #[test]
    fn config_roundtrip_with_windows_path() {
        let mut config = Config::default();
        config.bind(
            Agent::Muse,
            r"S:\rust",
            vec![r"S:\rust\GSV".to_string(), r"S:\rust\poolAI".to_string()],
        );
        config.bind(Agent::Xbot, "/home/owner/ecosystem", vec![]);
        let parsed = Config::from_json(&config.to_json()).expect("roundtrip");
        assert_eq!(parsed, config);
    }

    #[test]
    fn bind_replaces_only_that_agent_and_unbind_revokes() {
        let mut config = Config::default();
        config.bind(Agent::Muse, "/a", vec![]);
        config.bind(Agent::Xbot, "/b", vec![]);
        config.bind(Agent::Muse, "/c", vec!["/c/repo".to_string()]);
        assert_eq!(config.bindings.len(), 2);
        assert_eq!(config.binding(Agent::Muse).unwrap().workspace, "/c");
        assert!(config.unbind(Agent::Muse));
        assert!(!config.unbind(Agent::Muse), "second unbind is a no-op");
        assert!(config.binding(Agent::Xbot).is_some());
    }

    #[test]
    fn empty_and_corrupt_config() {
        assert_eq!(
            Config::from_json(&Config::default().to_json()).unwrap(),
            Config::default()
        );
        assert!(Config::from_json("{\"bindings\": [{\"agent\": \"nope\"}]}").is_err());
    }
}
