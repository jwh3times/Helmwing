use crate::*;
use regex_lite::Regex;
use serde::de::DeserializeOwned;
use std::io::Read;

macro_rules! model {
 ($name:ident { $($field:ident : $ty:ty),* $(,)? }) => {
 #[derive(Serialize, Deserialize,Clone,Debug)]
 #[serde(rename_all="camelCase", deny_unknown_fields)]
 pub struct $name { $(pub $field:$ty),* }
 };
}
model!(Workspace {version:u8,workspace_id:String,repositories:Vec<String>,checks:Vec<Definition>});
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Definition {
    Automated(Check),
    Human {
        id: String,
        inputs: Vec<String>,
        prompt: String,
    },
}
model!(Check{id:String,inputs:Vec<String>,cwd:String,tool:String,args:Vec<String>,timeout_seconds:u64,harness_revision:String});
model!(Bindings{version:u8,workspace_id:String,environment:String,roots:Vec<Root>,tools:Vec<Tool>});
model!(Root {
    alias: String,
    path: String,
    base: String
});
model!(Tool {
    key: String,
    executable: String
});
model!(Criterion {
    id: String,
    text: String
});
model!(Rule {
    id: String,
    text: String,
    rationale: String
});
model!(Spec{version:u8,change_id:String,revision:u64,owner:String,intent:String,exclusions:Vec<String>,criteria:Vec<Criterion>,decisions:Vec<Rule>});
model!(Plan{version:u8,workspace_id:String,change_id:String,revision:u64,spec_revision:u64,scope:Vec<Scope>,tasks:Vec<Task>,links:Vec<Link>,open_issues:Vec<String>});
model!(Scope {
    alias: String,
    mode: Mode,
    owner: String,
    reason: String
});
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    Change,
    VerifyOnly,
    Excluded,
}
model!(Task{id:String,repo:String,owner:String,work:String,criteria:Vec<String>,requires:Vec<String>,contracts:Vec<String>});
model!(Link{check:String,required:bool,criteria:Vec<String>});

pub struct Context {
    pub w: Workspace,
    pub b: Bindings,
    pub checks: Map<Check>,
    pub tools: Map<String>,
}
pub struct Project {
    pub ctx: Context,
    pub spec: Spec,
    pub text: String,
    pub plan: Plan,
    pub plan_text: String,
    pub scope: Map<Scope>,
    pub layers: Vec<Vec<String>>,
}
pub fn read(path: &str) -> Result<String> {
    let mut buf = Vec::new();
    File::open(path)
        .map_err(|_| invalid(format!("INPUT_MISSING {path}")))?
        .take(1048577)
        .read_to_end(&mut buf)?;
    ensure!(
        buf.len() <= 1048576 && !buf.contains(&0),
        "{path} expected UTF-8 under 1 MiB without NUL"
    );
    let text = String::from_utf8(buf).map_err(|_| invalid(format!("{path} invalid UTF-8")))?;
    Ok(text.trim_start_matches('\u{feff}').replace("\r\n", "\n"))
}
// Only the keywords in the shared, embedded v1 documents are supported.
pub fn validate(v: &Value, s: &Value, path: &str) -> Result<()> {
    if let Some(options) = s["oneOf"].as_array() {
        let chosen = options
            .iter()
            .find(|x| x["properties"]["kind"]["enum"][0] == v["kind"])
            .ok_or_else(|| invalid(format!("{path} unsupported kind")))?;
        return validate(v, chosen, path);
    }
    let valid = match s["type"].as_str() {
        Some("object") => {
            for k in s["required"].as_array().unwrap() {
                let k = k.as_str().unwrap();
                ensure!(v.get(k).is_some(), "{path}/{k} required")
            }
            if let Some(obj) = v.as_object() {
                for (k, child) in obj {
                    let sub = &s["properties"][k];
                    ensure!(!sub.is_null(), "{path}/{k} unknown field");
                    validate(child, sub, &format!("{path}/{k}"))?;
                }
                true
            } else {
                false
            }
        }
        Some("array") => {
            let mut seen = Set::new();
            if let Some(a) = v.as_array() {
                for (i, child) in a.iter().enumerate() {
                    validate(child, &s["items"], &format!("{path}/{i}"))?;
                    ensure!(
                        s["uniqueItems"] != true || seen.insert(child.to_string()),
                        "{path} duplicate item"
                    )
                }
                (s["minItems"].as_u64().unwrap_or(0)..=s["maxItems"].as_u64().unwrap_or(u64::MAX))
                    .contains(&(a.len() as u64))
            } else {
                false
            }
        }
        Some("string") => v.as_str().is_some_and(|x| {
            !x.trim().is_empty()
                && !x.contains('\0')
                && s["pattern"]
                    .as_str()
                    .is_none_or(|p| Regex::new(p).unwrap().is_match(x))
                && s["enum"].as_array().is_none_or(|a| a.contains(v))
        }),
        Some("boolean") => v.is_boolean(),
        Some("integer") => v.as_u64().is_some_and(|n| {
            n >= s["minimum"].as_u64().unwrap_or(0)
                && n <= s["maximum"].as_u64().unwrap_or(i64::MAX as u64)
        }),
        _ => false,
    };
    ensure!(
        valid && (s["const"].is_null() || s["const"] == *v),
        "{path} unsupported value or type"
    );
    Ok(())
}
pub fn decode<T: DeserializeOwned>(path: &str, text: &str, schema: &str) -> Result<T> {
    let err = |e: serde_json::Error| {
        invalid(format!(
            "{path} {}",
            e.to_string().replace("duplicate field", "duplicate key")
        ))
    };
    let value: Value = serde_json::from_str(text).map_err(err)?;
    validate(&value, &serde_json::from_str(schema).unwrap(), path)?;
    // Decode the original text again. A map alone would lose duplicate fields.
    serde_json::from_str(text).map_err(err)
}
impl Context {
    pub fn human(&self, key: &str) -> Option<(&[String], &str)> {
        self.w.checks.iter().find_map(|d| match d {
            Definition::Human { id, inputs, prompt } if id == key => {
                Some((inputs.as_slice(), prompt.as_str()))
            }
            _ => None,
        })
    }
    pub fn inputs(&self, key: &str) -> Option<&[String]> {
        self.checks
            .get(key)
            .map(|c| c.inputs.as_slice())
            .or_else(|| self.human(key).map(|v| v.0))
    }

    pub fn load() -> Result<Self> {
        let w: Workspace = decode(
            "workspace.json",
            &read("workspace.json")?,
            include_str!("../schemas/workspace.schema.json"),
        )?;
        let b: Bindings = decode(
            ".local/bindings.json",
            &read(".local/bindings.json")?,
            include_str!("../schemas/bindings.schema.json"),
        )?;
        ensure!(b.workspace_id == w.workspace_id, "workspaceId mismatch");
        let mut roots = Set::new();
        for r in &b.roots {
            ensure!(
                roots.insert(&r.alias) && w.repositories.contains(&r.alias),
                "duplicate or unknown binding {}",
                r.alias
            )
        }
        ensure!(roots.len() == w.repositories.len(), "missing binding");
        let mut tools = Map::new();
        for t in &b.tools {
            ensure!(
                tools.insert(t.key.clone(), t.executable.clone()).is_none(),
                "duplicate tool {}",
                t.key
            )
        }
        let mut checks = Map::new();
        let mut ids = Set::new();
        for item in &w.checks {
            let (id, inputs) = match item {
                Definition::Automated(c) => {
                    ensure!(
                        !c.harness_revision.starts_with("result-v")
                            || c.harness_revision
                                .strip_prefix("result-v1:")
                                .is_some_and(|v| !v.trim().is_empty()),
                        "unsupported structured result version {}",
                        c.id
                    );
                    ensure!(
                        c.inputs.contains(&c.cwd) && tools.contains_key(&c.tool),
                        "invalid cwd or tool {}",
                        c.id
                    );
                    checks.insert(c.id.clone(), c.clone());
                    (&c.id, &c.inputs)
                }
                Definition::Human { id, inputs, .. } => (id, inputs),
            };
            ensure!(ids.insert(id), "duplicate check {id}");
            ensure!(
                inputs.iter().all(|a| w.repositories.contains(a)),
                "unknown input {id}"
            );
        }
        Ok(Self {
            w,
            b,
            tools,
            checks,
        })
    }
}
impl Project {
    pub fn load(id: &str) -> Result<Self> {
        let ctx = Context::load()?;
        let path = format!("{id}.md");
        let text = read(&path)?;
        let fence =
            Regex::new(r"(?s)^# [^\n]+\n(?:[ \t]*\n)*```helmwing\n(.*?)\n```(?:\n|$)").unwrap();
        let m = fence
            .captures(&text)
            .filter(|_| text.matches("```helmwing").count() == 1)
            .ok_or_else(|| {
                invalid(format!(
                    "{path} expected heading and one helmwing JSON fence"
                ))
            })?;
        let spec: Spec = decode(&path, &m[1], include_str!("../schemas/spec.schema.json"))?;
        let path = format!("plans/{id}.json");
        let mut plan: Plan = decode(
            &path,
            &read(&path)?,
            include_str!("../schemas/plan.schema.json"),
        )?;
        ensure!(
            spec.change_id == id
                && plan.change_id == id
                && plan.workspace_id == ctx.w.workspace_id
                && plan.spec_revision == spec.revision,
            "review changeId, workspaceId and specRevision"
        );
        let plan_text = serde_json::to_string(&plan).unwrap();
        plan.links.sort_by(|a, b| a.check.cmp(&b.check));
        let mut p = Self {
            ctx,
            spec,
            text,
            plan,
            plan_text,
            scope: Map::new(),
            layers: vec![],
        };
        p.graph()?;
        Ok(p)
    }
    fn graph(&mut self) -> Result<()> {
        let mut ac = Set::new();
        let mut decisions = Set::new();
        for a in &self.spec.criteria {
            ensure!(ac.insert(&a.id), "duplicate criterion {}", a.id)
        }
        for r in &self.spec.decisions {
            ensure!(decisions.insert(&r.id), "duplicate decision {}", r.id)
        }
        for s in &self.plan.scope {
            ensure!(
                self.ctx.w.repositories.contains(&s.alias)
                    && self.scope.insert(s.alias.clone(), s.clone()).is_none(),
                "duplicate or unknown scope {}",
                s.alias
            )
        }
        for alias in &self.ctx.w.repositories {
            ensure!(
                self.scope.contains_key(alias),
                "MISSING_SCOPE {alias} add an explicit mode, owner and reason"
            );
        }
        let mut linked = Set::new();
        let mut used = Set::new();
        let mut combined = false;
        for l in &self.plan.links {
            ensure!(linked.insert(&l.check), "duplicate link {}", l.check);
            let inputs = self
                .ctx
                .inputs(&l.check)
                .ok_or_else(|| invalid(format!("unsupported or unknown check {}", l.check)))?;
            for a in &l.criteria {
                ensure!(ac.contains(a), "unknown criterion {a}")
            }
            for a in inputs {
                ensure!(self.scope[a].mode != Mode::Excluded, "excluded input {a}");
                if l.required {
                    used.insert(a);
                }
            }
            combined |= l.required && self.ctx.checks.contains_key(&l.check) && inputs.len() >= 2;
        }
        ensure!(combined, "COVERAGE_GAP add a required combined check");
        let mut tasks = Map::new();
        let mut covered = Set::new();
        let mut assigned = Set::new();
        for t in &self.plan.tasks {
            ensure!(
                tasks.insert(t.id.clone(), t).is_none()
                    && self
                        .scope
                        .get(&t.repo)
                        .is_some_and(|s| s.mode == Mode::Change),
                "duplicate task or invalid target {}",
                t.id
            );
            assigned.insert(&t.repo);
            for a in &t.criteria {
                ensure!(
                    ac.contains(a)
                        && self.plan.links.iter().any(|l| l.required
                            && l.criteria.contains(a)
                            && self
                                .ctx
                                .checks
                                .get(&l.check)
                                .is_some_and(|c| c.inputs.contains(&t.repo))),
                    "COVERAGE_GAP {a} {}",
                    t.id
                );
                covered.insert(a);
            }
        }
        ensure!(ac == covered, "COVERAGE_GAP unassigned criterion");
        for (a, s) in &self.scope {
            ensure!(
                match s.mode {
                    Mode::Excluded => true,
                    Mode::Change => assigned.contains(a),
                    Mode::VerifyOnly => used.contains(a),
                },
                "missing task or required evidence for {a}"
            )
        }
        let mut depths = Map::new();
        for t in &self.plan.tasks {
            let d = depth(&t.id, &tasks, &mut depths, &mut vec![])?;
            while self.layers.len() <= d {
                self.layers.push(vec![])
            }
            self.layers[d].push(t.id.clone())
        }
        for layer in &mut self.layers {
            layer.sort()
        }
        Ok(())
    }
}
fn depth(
    id: &str,
    tasks: &Map<&Task>,
    memo: &mut Map<usize>,
    path: &mut Vec<String>,
) -> Result<usize> {
    if let Some(d) = memo.get(id) {
        return Ok(*d);
    }
    if let Some(i) = path.iter().position(|s| s == id) {
        return Err(invalid(format!(
            "PLAN_CYCLE {} -> {id}",
            path[i..].join(" -> ")
        )));
    }
    ensure!(path.len() < 512, "dependency depth exceeds safety limit");
    let t = tasks
        .get(id)
        .ok_or_else(|| invalid(format!("missing prerequisite {id}")))?;
    path.push(id.into());
    let mut d = 0;
    for dep in &t.requires {
        d = d.max(depth(dep, tasks, memo, path)? + 1)
    }
    path.pop();
    memo.insert(id.into(), d);
    Ok(d)
}

// Decode the full projection, including nested records, to reject duplicate keys.
model!(Dependency { task: String, requires: Vec<String> });
model!(ReportRow {
    check: String, criteria: Vec<String>, expected: String, inputs: Vec<String>,
    next_action: String, observed: String, owner: String, required: bool, sequence: usize,
    source: String, status: String
});
model!(SavedReport {
    version: u8, workspace_id: String, change_id: String, spec_revision: u64,
    plan_revision: u64, time: String, decision: String, snapshot_id: String,
    criteria: Vec<Criterion>, dependencies: Vec<Dependency>, commits: Vec<handoff::Input>,
    results: Vec<ReportRow>, blockers: Vec<String>, freshness_notice: String
});
