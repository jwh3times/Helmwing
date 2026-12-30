//! Authoring operates only in the control directory under the workspace writer lock.
//! Incomplete registrations are allowed here. Execution always uses strict Context::load.
use crate::*;
use std::io::{IsTerminal, Write};

const WS: &str = "workspace.json";
const LOCAL: &str = ".local/bindings.json";
const W_SCHEMA: &str = include_str!("../schemas/workspace.schema.json");
const B_SCHEMA: &str = include_str!("../schemas/bindings.schema.json");
fn draft<T: serde::de::DeserializeOwned>(path: &str, schema: &str) -> Result<T> {
    maintenance::plain(Path::new(path))?;
    let mut schema: Value = serde_json::from_str(schema).unwrap();
    for k in ["repositories", "checks", "roots", "tools"] {
        if let Some(v) = schema["properties"].get_mut(k) {
            v["minItems"] = json!(0);
        }
    }
    decode(path, &read(path)?, &schema.to_string())
}
fn config() -> Result<(Workspace, Bindings)> {
    let w: Workspace = draft(WS, W_SCHEMA)?;
    let b: Bindings = draft(LOCAL, B_SCHEMA)?;
    ensure!(w.workspace_id == b.workspace_id, "workspaceId mismatch");
    Ok((w, b))
}
fn pretty(v: &impl Serialize) -> String {
    format!("{}\n", serde_json::to_string_pretty(v).unwrap())
}
fn save(path: &str, text: &str) -> Result<()> {
    ensure!(text.len() <= 1048576, "document exceeds 1 MiB");
    if !Path::new(path).try_exists()? {
        return create(path, text.as_bytes());
    }
    maintenance::plain(Path::new(path))?;
    let bytes = fs::read(path)?;
    if bytes == text.as_bytes() {
        return Ok(());
    }
    private(".local/backups")?;
    let seq = time::OffsetDateTime::now_utc().unix_timestamp_nanos();
    let name = Path::new(path).file_name().unwrap().to_string_lossy();
    let backup = format!(".local/backups/{seq}-{name}");
    create(&backup, &bytes)?;
    let tmp = format!(".local/backups/{seq}.stage");
    create(&tmp, text.as_bytes())?;
    ensure!(
        fs::read(path)? == bytes,
        "INPUT_CHANGED {path} review concurrent changes"
    );
    fs::rename(tmp, path)?;
    ensure!(
        fs::read(path)? == text.as_bytes(),
        "WRITE_FAILED inspect {backup}"
    );
    Ok(())
}
fn names(list: &str) -> Vec<String> {
    if list == "-" {
        vec![]
    } else {
        list.split(',').map(String::from).collect()
    }
}
fn key(id: &str) -> Result<()> {
    ensure!(
        regex_lite::Regex::new("^[a-z][a-z0-9-]{0,62}$")
            .unwrap()
            .is_match(id),
        "use lowercase aliases and hyphens"
    );
    Ok(())
}
fn register(
    w: &mut Workspace,
    b: &mut Bindings,
    op: &str,
    a: &str,
    path: &str,
    base: Option<&str>,
) -> Result<()> {
    key(a)?;
    let added = op == "add";
    ensure!(
        w.repositories.contains(&a.to_owned()) != added,
        "use add for a new alias or bind for an existing alias"
    );
    ensure!(
        !added || w.repositories.len() < 8,
        "register at most eight repositories"
    );
    let prior = b.roots.iter().find(|r| r.alias == a);
    let reference = base
        .or_else(|| prior.map(|r| r.base.as_str()))
        .unwrap_or("HEAD")
        .to_string();
    b.roots.retain(|r| r.alias != a);
    b.roots.push(Root {
        alias: a.into(),
        path: path.into(),
        base: reference,
    });
    let info = repos(b)?;
    let repo = &info[a];
    let root = b.roots.last_mut().unwrap();
    root.path = repo.root.clone();
    if added || base.is_some() || root.base == "HEAD" {
        root.base = repo.base.clone()
    }
    if added {
        w.repositories.push(a.into())
    }
    Ok(())
}
fn show(b: &Bindings, only: Option<&str>) -> Result<()> {
    let items = repos(b)?;
    if let Some(a) = only {
        ensure!(items.contains_key(a), "UNKNOWN_ALIAS {a}")
    }
    for (a, r) in items {
        if only.is_some_and(|x| x != a) {
            continue;
        }
        println!(
            "{a}  {:?}  {}  {}  base {}",
            r.branch,
            r.head,
            if r.dirty { "dirty" } else { "clean" },
            r.base
        );
        if only.is_some() {
            println!("Local root {:?}", r.root)
        }
        for file in ["AGENTS.md", "CLAUDE.md"] {
            if Path::new(&r.root).join(file).is_file() {
                println!("  {file} available for explicit review")
            }
        }
    }
    Ok(())
}
pub fn list() -> Result<u8> {
    let (_, b) = config()?;
    show(&b, None)?;
    Ok(0)
}
pub fn instructions(p: &Project, repos: &Map<Repo>) -> Result<Map<String>> {
    let mut identities = Map::new();
    for t in &p.plan.tasks {
        for file in ["AGENTS.md", "CLAUDE.md"] {
            if t.contracts.contains(&format!("Review {file}")) {
                let path = Path::new(&repos[&t.repo].root).join(file);
                maintenance::plain(&path)?;
                let text = read(
                    path.to_str()
                        .ok_or_else(|| invalid("invalid instruction path"))?,
                )?;
                identities.insert(format!("{}:{file}", t.repo), hash(&text));
            }
        }
    }
    Ok(identities)
}
fn prompt(label: &str) -> Result<String> {
    print!("{label} > ");
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    ensure!(!line.trim().is_empty(), "setup cancelled");
    Ok(line.trim().into())
}
pub fn run(args: &[String]) -> Result<u8> {
    let a: Vec<_> = args.iter().map(String::as_str).collect();
    if a == ["setup"] {
        ensure!(
            io::stdin().is_terminal(),
            "use init and repo add for unattended setup"
        );
        execute(&Options {
            cmd: "init".into(),
            root: ".".into(),
            ..Default::default()
        })?;
    }
    check_directory(".local")?;
    let _guard = lock(".local")?;
    let (mut w, mut b) = config()?;
    if a[0] == "repo" && a.len() == 2 && a[1] == "list" {
        show(&b, None)?;
        return Ok(0);
    }
    if let ["repo", "show", id] = a.as_slice() {
        show(&b, Some(id))?;
        return Ok(0);
    }
    let mut findings = vec![];
    preflight::privacy(&mut findings)?;
    if a == ["doctor"] {
        show(&b, None)?;
        if w.repositories.len() < 2 {
            findings.push(json!(
                "Register at least two repositories with helmwing repo add ALIAS PATH."
            ))
        }
        if !w
            .checks
            .iter()
            .any(|c| matches!(c,Definition::Automated(x) if x.inputs.len()>1))
        {
            findings.push(json!(
                "Add a combined automated check with helmwing check add. See helmwing guide."
            ))
        }
        if w.repositories.len() != b.roots.len() {
            findings.push(json!(
                "Bind every alias with helmwing repo bind ALIAS PATH."
            ))
        }
        for t in &b.tools {
            if !Path::new(&t.executable).is_absolute() || !Path::new(&t.executable).is_file() {
                findings.push(json!(format!("Rebind tool {}", t.key)))
            }
        }
        if findings.is_empty() {
            Context::load()?;
        }
        emit(
            &json!({"workspaceId":w.workspace_id,"setupOk":findings.is_empty(),"findings":findings}),
            false,
        );
        return Ok(if findings.is_empty() { 0 } else { 2 });
    }
    ensure!(
        findings.is_empty(),
        "PRIVATE_IGNORE review doctor before authoring"
    );
    let oldw = pretty(&w);
    let oldb = pretty(&b);
    match a.as_slice() {
        ["setup"] => {
            ensure!(
                w.repositories.is_empty(),
                "use repo add in an existing workspace"
            );
            w.workspace_id = prompt("Workspace identifier")?;
            key(&w.workspace_id)?;
            b.workspace_id = w.workspace_id.clone();
            for i in 1..=2 {
                let alias = prompt(&format!("Repository {i} alias"))?;
                register(&mut w, &mut b, "add", &alias, &prompt("Git root")?, None)?;
            }
            show(&b, None)?;
            ensure!(
                prompt("Type save to register these repositories")? == "save",
                "setup cancelled"
            );
        }
        ["repo", op @ ("add" | "bind"), alias, path, rest @ ..] if rest.len() <= 1 => {
            register(&mut w, &mut b, op, alias, path, rest.first().copied())?;
            show(&b, Some(alias))?;
        }
        ["repo", "remove", alias, rest @ ..] if rest.is_empty() || rest == &["--dry-run"] => {
            ensure!(
                w.repositories.iter().any(|x| x == alias),
                "UNKNOWN_ALIAS {alias}"
            );
            ensure!(
                w.checks.iter().all(|c| match c {
                    Definition::Automated(c) => &c.inputs,
                    Definition::Human { inputs, .. } => inputs,
                }
                .iter()
                .all(|x| x != alias)),
                "alias is used by a check"
            );
            ensure!(
                fs::read_dir("plans")?.next().is_none(),
                "review existing plans before removing aliases"
            );
            if !rest.is_empty() {
                println!("Would unregister {alias}. Checkout retained.");
                return Ok(0);
            }
            w.repositories.retain(|x| x != alias);
            b.roots.retain(|x| x.alias != *alias);
        }
        ["tool", "bind", name, path] => {
            key(name)?;
            ensure!(
                Path::new(path).is_absolute() && Path::new(path).is_file(),
                "TOOL_MISSING use an absolute executable"
            );
            b.tools.retain(|t| t.key != *name);
            b.tools.push(Tool {
                key: name.to_string(),
                executable: path.to_string(),
            });
        }
        ["check", kind, id, rest @ ..] => {
            key(id)?;
            ensure!(
                !w.checks.iter().any(|d| match d {
                    Definition::Automated(c) => c.id == *id,
                    Definition::Human { id: x, .. } => x == id,
                }),
                "duplicate check"
            );
            let definition = match (*kind, rest) {
                ("human", [inputs, prompt]) => Definition::Human {
                    id: id.to_string(),
                    inputs: names(inputs),
                    prompt: prompt.to_string(),
                },
                ("add", [cwd, inputs, tool, rev, "--", args @ ..]) => {
                    ensure!(
                        b.tools.iter().any(|t| t.key == *tool)
                            && names(inputs).iter().any(|x| x == cwd),
                        "register tool and include cwd in inputs"
                    );
                    Definition::Automated(Check {
                        id: id.to_string(),
                        inputs: names(inputs),
                        cwd: cwd.to_string(),
                        tool: tool.to_string(),
                        harness_revision: rev.to_string(),
                        timeout_seconds: 120,
                        args: args.iter().map(|x| x.to_string()).collect(),
                    })
                }
                _ => return Err(invalid("see check --help")),
            };
            let aliases = match &definition {
                Definition::Automated(c) => &c.inputs,
                Definition::Human { inputs, .. } => inputs,
            };
            ensure!(
                aliases.iter().all(|x| w.repositories.contains(x)),
                "unknown input"
            );
            w.checks.push(definition);
        }
        ["change", op, id, rest @ ..] => return change(&w, op, id, rest),
        _ => return Err(invalid("see --help for authoring syntax")),
    }
    for (schema, data) in [(W_SCHEMA, json!(w)), (B_SCHEMA, json!(b))] {
        let mut rules: Value = serde_json::from_str(schema).unwrap();
        for k in ["repositories", "checks", "roots", "tools"] {
            if let Some(v) = rules["properties"].get_mut(k) {
                v["minItems"] = json!(0)
            }
        }
        validate(&data, &rules, "registration")?;
    }
    if oldb != pretty(&b) {
        save(LOCAL, &pretty(&b))?
    }
    if oldw != pretty(&w) {
        save(WS, &pretty(&w))?
    }
    println!("Updated local configuration. Run doctor before planning.");
    Ok(0)
}
fn change(w: &Workspace, op: &str, id: &str, args: &[&str]) -> Result<u8> {
    ensure!(
        regex_lite::Regex::new("^[A-Z]+-[0-9]+$")
            .unwrap()
            .is_match(id),
        "invalid change ID"
    );
    check_directory("plans")?;
    let md = format!("{id}.md");
    let path = format!("plans/{id}.json");
    let spec_schema = include_str!("../schemas/spec.schema.json");
    let plan_schema = include_str!("../schemas/plan.schema.json");
    let mut prefix = format!("# {id}\n\n```helmwing\n");
    let mut suffix = "\n```\n".to_string();
    let (spec, plan) = if let ("new", [owner, intent, text]) = (op, args) {
        ensure!(
            !Path::new(&md).try_exists()? && !Path::new(&path).try_exists()?,
            "OUTPUT_EXISTS choose another change ID"
        );
        let ctx = Context::load()?;
        let spec = Spec {
            version: 1,
            change_id: id.into(),
            owner: owner.to_string(),
            revision: 1,
            intent: intent.to_string(),
            criteria: vec![Criterion {
                id: "AC-01".into(),
                text: text.to_string(),
            }],
            decisions: vec![],
            exclusions: vec![],
        };
        let scope = w
            .repositories
            .iter()
            .map(|a| Scope {
                alias: a.clone(),
                mode: Mode::Change,
                owner: owner.to_string(),
                reason: intent.to_string(),
            })
            .collect();
        let tasks = w
            .repositories
            .iter()
            .map(|a| Task {
                id: a.clone(),
                repo: a.clone(),
                owner: owner.to_string(),
                work: intent.to_string(),
                criteria: vec!["AC-01".into()],
                requires: vec![],
                contracts: vec![],
            })
            .collect();
        let links = w
            .checks
            .iter()
            .map(|d| {
                let name = match d {
                    Definition::Human { id, .. } => id,
                    Definition::Automated(c) => &c.id,
                };
                Link {
                    check: name.clone(),
                    criteria: vec!["AC-01".into()],
                    required: ctx.checks.contains_key(name),
                }
            })
            .collect();
        (
            spec,
            Plan {
                version: 1,
                workspace_id: w.workspace_id.clone(),
                change_id: id.into(),
                revision: 1,
                spec_revision: 1,
                scope,
                tasks,
                links,
                open_issues: vec![],
            },
        )
    } else {
        maintenance::plain(Path::new(&md))?;
        maintenance::plain(Path::new(&path))?;
        let raw = read(&md)?;
        ensure!(
            raw.matches("```helmwing").count() == 1,
            "expected one helmwing fence"
        );
        let (head, body) = raw
            .split_once("```helmwing\n")
            .ok_or_else(|| invalid("missing spec fence"))?;
        let (body, tail) = body
            .split_once("\n```")
            .ok_or_else(|| invalid("missing closing fence"))?;
        prefix = format!("{head}```helmwing\n");
        suffix = format!("\n```{tail}");
        let mut spec: Spec = decode(&md, body, spec_schema)?;
        let mut plan: Plan = decode(&path, &read(&path)?, plan_schema)?;
        ensure!(
            spec.change_id == id
                && plan.change_id == id
                && plan.workspace_id == w.workspace_id
                && plan.spec_revision == spec.revision,
            "check change and workspace identities"
        );
        if op == "draft" && args.is_empty() {
            let mut issues = plan.open_issues.clone();
            for a in &w.repositories {
                if !plan.scope.iter().any(|s| s.alias == *a) {
                    issues.push(format!("Missing scope {a}"))
                }
            }
            for c in &spec.criteria {
                if !plan.tasks.iter().any(|t| t.criteria.contains(&c.id)) {
                    issues.push(format!("Assign {}", c.id))
                }
                if !plan
                    .links
                    .iter()
                    .any(|l| l.required && l.criteria.contains(&c.id))
                {
                    issues.push(format!("Link required evidence to {}", c.id))
                }
            }
            if let Err(e) = Project::load(id) {
                issues.push(e.1)
            }
            emit(
                &json!({"draft":plan,"criteria":spec.criteria,"findings":issues}),
                false,
            );
            return Ok(if issues.is_empty() { 0 } else { 2 });
        }
        plan.revision = plan
            .revision
            .checked_add(1)
            .ok_or_else(|| invalid("revision overflow"))?;
        match (op, args) {
            ("exclude", [item]) => spec.exclusions.push(item.to_string()),
            ("criterion", [name, text]) => {
                if let Some(c) = spec.criteria.iter_mut().find(|c| c.id == *name) {
                    c.text = text.to_string()
                } else {
                    spec.criteria.push(Criterion {
                        id: name.to_string(),
                        text: text.to_string(),
                    })
                }
            }
            ("task", [alias, owner, work, criteria, deps]) => {
                ensure!(
                    plan.scope
                        .iter()
                        .any(|s| s.alias == *alias && s.mode == Mode::Change),
                    "choose a change alias"
                );
                let mut rows = plan.tasks.iter_mut().filter(|t| t.repo == *alias);
                if let Some(t) = rows.next() {
                    ensure!(
                        rows.next().is_none(),
                        "multiple tasks for alias. Edit the plan directly"
                    );
                    t.owner = owner.to_string();
                    t.work = work.to_string();
                    t.criteria = names(criteria);
                    t.requires = names(deps)
                } else {
                    plan.tasks.push(Task {
                        id: alias.to_string(),
                        repo: alias.to_string(),
                        owner: owner.to_string(),
                        work: work.to_string(),
                        criteria: names(criteria),
                        requires: names(deps),
                        contracts: vec![],
                    })
                }
            }
            ("scope", [alias, mode, owner, reason]) => {
                ensure!(w.repositories.iter().any(|a| a == alias), "unknown alias");
                let mode = match *mode {
                    "change" => Mode::Change,
                    "verify-only" => Mode::VerifyOnly,
                    "excluded" => Mode::Excluded,
                    _ => return Err(invalid("unknown scope mode")),
                };
                plan.scope.retain(|s| s.alias != *alias);
                plan.scope.push(Scope {
                    alias: alias.to_string(),
                    owner: owner.to_string(),
                    mode,
                    reason: reason.to_string(),
                });
                if mode != Mode::Change {
                    plan.tasks.retain(|t| t.repo != *alias)
                }
            }
            ("link", [check, priority, criteria]) => {
                let required = match *priority {
                    "required" => true,
                    "advisory" => false,
                    _ => return Err(invalid("choose required or advisory")),
                };
                ensure!(Context::load()?.inputs(check).is_some(), "unknown check");
                plan.links.retain(|l| l.check != *check);
                plan.links.push(Link {
                    check: check.to_string(),
                    criteria: names(criteria),
                    required,
                });
            }
            ("instruction", [alias, file @ ("AGENTS.md" | "CLAUDE.md")]) => {
                let mut found = false;
                for t in plan.tasks.iter_mut().filter(|t| t.repo == *alias) {
                    let marker = format!("Review {file}");
                    if !t.contracts.contains(&marker) {
                        t.contracts.push(marker)
                    }
                    found = true;
                }
                ensure!(found, "choose a change task")
            }
            ("issue", [question]) => plan.open_issues.push(question.to_string()),
            ("resolve", [question, text, why]) => {
                ensure!(
                    plan.open_issues.iter().any(|q| q == question),
                    "unknown question"
                );
                plan.open_issues.retain(|q| q != question);
                spec.decisions.push(Rule {
                    id: format!("D-{}", plan.revision),
                    text: text.to_string(),
                    rationale: format!("{question} — {why}"),
                })
            }
            _ => return Err(invalid("see change --help")),
        }
        if matches!(op, "criterion" | "resolve" | "exclude") {
            spec.revision = spec
                .revision
                .checked_add(1)
                .ok_or_else(|| invalid("revision overflow"))?;
            plan.spec_revision = spec.revision
        }
        (spec, plan)
    };
    validate(
        &json!(spec),
        &serde_json::from_str(spec_schema).unwrap(),
        "spec",
    )?;
    validate(
        &json!(plan),
        &serde_json::from_str(plan_schema).unwrap(),
        "plan",
    )?;
    if matches!(op, "new" | "criterion" | "resolve" | "exclude") {
        save(
            &md,
            &format!("{prefix}{}{suffix}", pretty(&spec).trim_end()),
        )?;
    }
    save(&path, &pretty(&plan))?;
    println!(
        "Draft {id} revision {}. Inspect scope, owners and coverage with change draft {id}.",
        plan.revision
    );
    Ok(0)
}
