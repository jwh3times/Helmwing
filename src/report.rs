use crate::*;
use std::fmt::Write;
fn e(x: &Value) -> String {
    x.as_str()
        .map(|s| {
            s.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&#34;")
                .replace('\'', "&#39;")
        })
        .unwrap_or_else(|| x.as_u64().unwrap_or_default().to_string())
}
fn join(v: &Value, sep: &str) -> String {
    v.as_array()
        .unwrap()
        .iter()
        .map(e)
        .collect::<Vec<_>>()
        .join(sep)
}
pub fn html(m: &Value, repo: &str) -> String {
    let template = include_str!("../report.html");
    let prefix = template.split("<title>").next().unwrap();
    let css = template
        .split_once("<style>")
        .unwrap()
        .1
        .split_once("</style>")
        .unwrap()
        .0;
    let logo = include_str!("../logo.svg");
    let id = e(&m["changeId"]);
    let decision = e(&m["decision"]);
    let title = match decision.as_str() {
        "ready-for-review" => "Ready for review",
        "review-required" => "Review required",
        "blocked" => "Blocked",
        _ => "Plan required",
    };
    let mut h = format!(
        "{prefix}<title>{id} · {decision} | Helmwing</title><style>{css}</style><header>{logo}<small>{} / {id} · SPEC {} · PLAN {}</small></header><main><h1>{title}</h1><p>{} · {}</p>",
        e(&m["workspaceId"]),
        e(&m["specRevision"]),
        e(&m["planRevision"]),
        e(&m["time"]),
        e(&m["snapshotId"])
    );
    let rows = m["results"].as_array().unwrap();
    for b in m["blockers"].as_array().unwrap() {
        write!(h, "<p>{}</p>", e(b)).unwrap()
    }
    for r in rows {
        if r["required"] == true && r["status"] == "failed" {
            write!(
                h,
                "<p>{}</p><p><b>Next</b> &nbsp; {}</p>",
                e(&r["observed"]),
                e(&r["nextAction"])
            )
            .unwrap()
        }
    }
    write!(
        h,
        "</main><p>{}</p><h2>Acceptance criteria</h2>",
        e(&m["freshnessNotice"])
    )
    .unwrap();
    for c in m["criteria"].as_array().unwrap() {
        write!(
            h,
            "<p><b>{} · {}</b> &nbsp; {}</p>",
            e(&c["id"]),
            criterion_state(rows, &c["id"]),
            e(&c["text"])
        )
        .unwrap()
    }
    h.push_str("<h2>Task order</h2>");
    for t in m["dependencies"].as_array().unwrap() {
        let req = join(&t["requires"], ", ");
        write!(
            h,
            "<p><code>{}</code> {}</p>",
            e(&t["task"]),
            if req.is_empty() {
                "· independent".into()
            } else {
                format!("after {req}")
            }
        )
        .unwrap()
    }
    h.push_str("<h2>Evidence</h2>");
    if !repo.is_empty() {
        write!(
            h,
            "<p>Showing checks involving {repo}. The decision covers all repositories.</p>"
        )
        .unwrap();
    }
    for r in rows {
        if !shown(r, repo) {
            continue;
        }
        let kind = if r["source"] == "human" {
            "Human observation"
        } else if r["inputs"].as_array().unwrap().len() > 1 {
            "Combined"
        } else {
            "Local"
        };
        write!(h, "<p><b>{kind}</b></p>").unwrap();
        let st = e(&r["status"]);
        write!(h,r#"<article class="{st}"><div class="line"><h3>{} · {}</h3><strong>{st} · {}</strong></div><small>{} · {} · #{}</small>"#,e(&r["check"]),e(&r["owner"]),if r["required"]==true{"required"}else{"advisory"},join(&r["criteria"]," / "),e(&r["source"]),e(&r["sequence"])).unwrap();
        for (k, name) in [
            ("expected", "Expected"),
            ("observed", "Observed"),
            ("nextAction", "Next"),
        ] {
            write!(h, "<p><b>{name}</b> &nbsp; {}</p>", e(&r[k])).unwrap()
        }
        for a in r["inputs"].as_array().unwrap() {
            let a = e(a);
            write!(h, "<a href=\"#rev-{a}\">{a}</a> &nbsp; ").unwrap()
        }
        h.push_str("</article>");
    }
    h.push_str("<h2>Revision set</h2>");
    for r in m["commits"].as_array().unwrap() {
        let a = e(&r["alias"]);
        write!(h,"<section id=\"rev-{a}\"><b>{a}</b><p>Base &nbsp; <code>{}</code></p><p>Candidate &nbsp; <code>{}</code></p></section>",e(&r["base"]),e(&r["candidate"])).unwrap()
    }
    write!(h,"<p>Compare each candidate with <code>git rev-parse HEAD</code> in that checkout. Run <code>helmwing status {id}</code> from the coordination directory.</p><footer>Helmwing &nbsp; / &nbsp; Many paths. One outcome.</footer></html>").unwrap();
    h
}
fn shown(row: &Value, repo: &str) -> bool {
    repo.is_empty() || row["inputs"].as_array().unwrap().iter().any(|v| v == repo)
}
pub fn display(full: &Value, o: &Options) -> Result<u8> {
    let mut projection = full.clone();
    if !o.repo.is_empty() {
        projection["results"]
            .as_array_mut()
            .unwrap()
            .retain(|r| shown(r, &o.repo));
        projection["freshnessNotice"] = json!(format!(
            "Filtered to {}. Decision and blockers cover the full change. {}",
            o.repo,
            full["freshnessNotice"].as_str().unwrap()
        ));
    }
    let m = &projection;
    if o.cmd == "report" {
        let data = if o.format == "html" {
            html(full, &o.repo)
        } else {
            format!("{m}\n")
        };
        if let Some(out) = &o.out {
            export(out, data.as_bytes())?;
            emit(&json!({"decision":m["decision"],"saved":out}), true)
        } else {
            print!("{data}")
        }
        return Ok(0);
    }
    if o.json {
        emit(m, true)
    } else {
        println!("{} · {}", m["decision"].as_str().unwrap(), o.id);
        for c in m["commits"].as_array().unwrap() {
            println!(
                "  {:<20} {}",
                c["alias"].as_str().unwrap(),
                &c["candidate"].as_str().unwrap()[..12]
            );
        }
        for r in m["results"].as_array().unwrap() {
            println!(
                "{:<14} {:<18} {}   {}",
                r["status"].as_str().unwrap(),
                r["check"].as_str().unwrap(),
                r["owner"].as_str().unwrap(),
                r["observed"].as_str().unwrap()
            );
            if r["status"] != "passed" {
                println!(
                    "  Expected  {}\n  Next      {}",
                    r["expected"].as_str().unwrap(),
                    r["nextAction"].as_str().unwrap()
                );
            }
        }
        for b in m["blockers"].as_array().unwrap() {
            println!("• {}", b.as_str().unwrap())
        }
    }
    Ok(match m["decision"].as_str().unwrap() {
        "ready-for-review" => 0,
        "blocked" => 1,
        "review-required" => 2,
        _ => 3,
    })
}
pub fn plan(info: &Value) {
    println!(
        "{}  spec {}  plan {}  {}",
        info["changeId"].as_str().unwrap(),
        info["specRevision"],
        info["planRevision"],
        if info["confirmed"] == true {
            "confirmed"
        } else {
            "draft"
        }
    );
    println!("{}", info["intent"]);
    if let Some(old) = info.get("previous") {
        println!(
            "Changed since spec {} plan {}. Review complete previous and current content with --json.",
            old["spec_revision"], old["revision"]
        );
        if let Some(Ok(prior)) = old["plan"].as_str().map(serde_json::from_str::<Value>) {
            for (k, current) in [
                ("scope", "scope"),
                ("links", "checks"),
                ("tasks", "tasks"),
                ("openIssues", "questions"),
            ] {
                if prior[k] != info[current] {
                    println!("  Updated {current}")
                }
            }
        }
    }
    for c in info["criteria"].as_array().unwrap() {
        println!("  {}  {}", c["id"], c["text"])
    }
    for row in info["scope"].as_array().unwrap() {
        println!(
            "  {}  {}  {}  {}",
            row["alias"], row["mode"], row["owner"], row["reason"]
        )
    }
    for (index, layer) in info["layers"].as_array().unwrap().iter().enumerate() {
        println!("Stage {}  {layer}", index + 1);
        for id in layer.as_array().unwrap() {
            let t = info["tasks"]
                .as_array()
                .unwrap()
                .iter()
                .find(|t| t["id"] == *id)
                .unwrap();
            let v = &info["progress"][id.as_str().unwrap()];
            println!(
                "  {id}  {}  {}  {}  {}",
                t["repo"], t["owner"], t["work"], t["criteria"]
            );
            println!("    {}  {}", v["state"], v["action"]);
            if !t["contracts"].as_array().unwrap().is_empty() {
                println!("    Contracts and instructions  {}", t["contracts"])
            }
            for question in v["questions"].as_array().unwrap() {
                println!("    Question  {question}")
            }
        }
    }
    for check in info["checks"].as_array().unwrap() {
        let row = info["evidence"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["check"] == check["check"])
            .unwrap();
        println!(
            "  {}  {}  {}  inputs {}  {}",
            check["check"],
            if check["required"] == true {
                "required"
            } else {
                "advisory"
            },
            check["criteria"],
            row["inputs"],
            row["status"]
        );
    }
    for d in info["decisions"].as_array().unwrap() {
        println!("Decision  {}  {}", d["text"], d["rationale"])
    }
    for x in info["exclusions"].as_array().unwrap() {
        println!("Excluded  {x}")
    }
    for q in info["questions"].as_array().unwrap() {
        println!("Open question  {q}")
    }
}
