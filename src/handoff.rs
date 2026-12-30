//! Portable v1 messages. Only locally issued, current packets can receive credit.
use crate::*;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
macro_rules! message {
 ($name:ident { $($field:ident : $ty:ty),* }) => {
 #[derive(Serialize, Deserialize,Clone,PartialEq,Debug)]
 #[serde(rename_all="camelCase",deny_unknown_fields)]
 pub struct $name { $(pub $field:$ty),* }
 };
}
message!(Upstream {
    alias: String,
    commit: String
});
message!(Returned{version:u8,workspace_id:String,change_id:String,plan_revision:u64,packet_id:String,task_id:String,repo:String,upstream:Vec<Upstream>,return_id:String,contributor:String,candidate:String,notes:String,questions:Vec<String>,time:String});
message!(Input {
    alias: String,
    base: String,
    candidate: String
});
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Observation {
    pub version: u8,
    pub workspace_id: String,
    pub change_id: String,
    pub plan_revision: u64,
    pub check: String,
    pub actor: String,
    pub time: String,
    pub statement: String,
    pub outcome: String,
    pub inputs: Vec<Input>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
}
#[derive(Serialize, Deserialize)]
struct Request {
    key: String,
    id: String,
    at: String,
}
#[derive(Serialize, Deserialize)]
struct Issued {
    body: Value,
    context: String,
    at: String,
}
#[derive(Serialize, Deserialize)]
struct Resolution {
    question_ids: Vec<String>,
    replacement: String,
    operator: String,
    answer: String,
    time: String,
}
fn question_ids(r: &Returned) -> Vec<String> {
    r.questions
        .iter()
        .enumerate()
        .map(|(i, _)| format!("{}#{}", r.return_id, i + 1))
        .collect()
}
#[derive(Default, Serialize, Deserialize)]
pub struct Book {
    packets: Vec<Issued>,
    returns: Vec<(usize, Returned)>,
    pub observations: Vec<(String, Observation)>,
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    requests: Map<Request>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    resolutions: Vec<Resolution>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub repo: String,
    pub state: &'static str,
    pub action: &'static str,
    packet_id: Option<String>,
    return_id: Option<String>,
    receipt: Option<Returned>,
    waiting_for: Vec<String>,
    questions: Vec<String>,
    question_ids: Vec<String>,
    #[serde(skip)]
    context: String,
}
fn epoch(l: &Ledger, a: &str) -> usize {
    l.epoch[&format!("repo:{a}")]
}
pub fn progress(p: &Project, s: &Snapshot, l: &Ledger) -> Map<Progress> {
    let mut rows: Map<Progress> = Map::new();
    for id in p.layers.iter().flatten() {
        let t = p.plan.tasks.iter().find(|t| &t.id == id).unwrap();
        let r = &s.repos[&t.repo];
        let waiting_for: Vec<_> = t
            .requires
            .iter()
            .filter(|k| rows[*k].state != "returned")
            .cloned()
            .collect();
        let prior: Vec<_> = t
            .requires
            .iter()
            .map(|k| (&rows[k].return_id, &rows[k].packet_id))
            .collect();
        let context = hash(&(&s.intent, l.confirmations.len(), prior, &r.base));
        let last = l
            .book
            .packets
            .iter()
            .rev()
            .find(|i| i.body["taskId"] == *id);
        let active = last
            .filter(|i| i.context == context && waiting_for.is_empty() && l.current == s.intent);
        let packet_id = active.map(|i| i.body["packetId"].as_str().unwrap().to_owned());
        let receipt = l
            .book
            .returns
            .iter()
            .rev()
            .find(|(_, x)| Some(&x.packet_id) == packet_id.as_ref());
        let mut questions = vec![];
        let (state, action) = if l.current != s.intent {
            ("unconfirmed", "Confirm the plan.")
        } else if !waiting_for.is_empty() {
            ("blocked", "Complete prerequisites.")
        } else if r.dirty {
            ("dirty", "Commit or clean this checkout.")
        } else if let Some((e, x)) = receipt {
            questions = x.questions.clone();
            if *e != epoch(l, &t.repo) || x.candidate != r.head {
                ("stale", "Reissue the packet for this candidate.")
            } else if !questions.is_empty() {
                (
                    "question",
                    "Review questions in plan and reissue after resolution.",
                )
            } else {
                ("returned", "Verify the candidate.")
            }
        } else if active.is_some() {
            ("issued", "Record the reviewed commit.")
        } else if last.is_some() {
            ("stale", "Reissue the packet.")
        } else {
            ("eligible", "Issue a packet.")
        };
        rows.insert(
            id.clone(),
            Progress {
                repo: t.repo.clone(),
                state,
                action,
                packet_id,
                receipt: receipt.map(|(_, x)| x.clone()),
                return_id: receipt.map(|(_, x)| x.return_id.clone()),
                waiting_for,
                questions,
                question_ids: receipt.map(|(_, x)| question_ids(x)).unwrap_or_default(),
                context,
            },
        );
    }
    rows
}
pub fn time_ok(stamp: &str) -> Result<()> {
    let at = OffsetDateTime::parse(stamp, &Rfc3339)
        .map_err(|_| invalid("INVALID_TIME use UTC RFC3339"))?;
    ensure!(
        at <= OffsetDateTime::now_utc() + time::Duration::minutes(5),
        "INVALID_TIME future timestamp"
    );
    Ok(())
}
fn portable(v: &Value) -> bool {
    match v {
        Value::String(x) => safe(x) == x && !x.contains("://"),
        Value::Object(m) => m.values().all(portable),
        Value::Array(a) => a.iter().all(portable),
        _ => true,
    }
}
fn markdown(body: &Value) -> String {
    let mut text = format!(
        "# {} · {}\n\n",
        body["changeId"].as_str().unwrap(),
        body["repo"].as_str().unwrap()
    );
    for k in [
        "work",
        "escalation",
        "criteria",
        "decisions",
        "contracts",
        "exclusions",
        "checks",
        "upstream",
        "base",
        "taskId",
        "packetId",
        "workspaceId",
        "specRevision",
        "planRevision",
        "version",
    ] {
        let v = &body[k];
        let s = v
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| format!("{v:#}"));
        text.push_str(&format!("## {k}\n\n"));
        for line in s.lines() {
            text.push_str(&format!("    {line}\n"));
        }
        text.push('\n');
    }
    text
}
fn issue(
    o: &Options,
    p: &Project,
    s: &Snapshot,
    l: &mut Ledger,
    dir: &str,
    t: &Task,
    row: &Progress,
) -> Result<u8> {
    let r = &s.repos[&t.repo];
    ensure!(
        row.waiting_for.is_empty(),
        "PREREQUISITE {} requires {:?}",
        t.id,
        row.waiting_for
    );
    ensure!(!r.dirty, "DIRTY_INPUT {}", t.repo);
    git(
        &r.root,
        &t.repo,
        &["merge-base", "--is-ancestor", &r.base, &r.head],
    )?;
    let stamp = now();
    let id = format!(
        "P-{}-{}",
        l.book.packets.len() + 1,
        &hash(&(&stamp, &row.context, &t.id, &r.head))[..20]
    );
    let criteria: Vec<_> = p
        .spec
        .criteria
        .iter()
        .filter(|x| t.criteria.contains(&x.id))
        .collect();
    let aliases: Set<_> = t
        .requires
        .iter()
        .map(|k| &p.plan.tasks.iter().find(|x| &x.id == k).unwrap().repo)
        .collect();
    let upstream: Vec<_> = aliases
        .iter()
        .map(|a| json!({"alias":a,"commit":s.repos[*a].head}))
        .collect();
    let checks: Vec<_> = p
        .plan
        .links
        .iter()
        .filter(|x| {
            p.ctx.inputs(&x.check).unwrap().contains(&t.repo)
                && x.criteria.iter().any(|a| t.criteria.contains(a))
        })
        .map(|x| &x.check)
        .collect();
    let mut exclusions = p.spec.exclusions.clone();
    for scope in &p.plan.scope {
        if scope.mode != Mode::Change {
            let msg = format!("Do not modify {}.", scope.alias);
            if !exclusions.contains(&msg) {
                exclusions.push(msg);
            }
        }
    }
    let mut body = json!({"version":1,"workspaceId":p.ctx.w.workspace_id,"changeId":o.id,"taskId":t.id,"repo":t.repo,"specRevision":p.spec.revision,"planRevision":p.plan.revision,"work":format!("{} Shared intent — {}",t.work,p.spec.intent),"criteria":criteria,"decisions":p.spec.decisions,"contracts":t.contracts,"exclusions":exclusions,"checks":checks,"escalation":format!("Advisory boundary. Work only in {}. Return questions to {} before expanding scope. This packet supersedes prior packets for this task.",t.repo,t.owner)});
    ensure!(
        portable(&body),
        "PACKET_PRIVACY {} remove sensitive text or paths from the handoff fields",
        t.id
    );
    body["packetId"] = if o.dry {
        json!("PREVIEW-NOT-ISSUED")
    } else {
        json!(id)
    };
    body["base"] = json!(r.head);
    body["upstream"] = json!(upstream);
    validate(
        &body,
        &serde_json::from_str(include_str!("../schemas/packet.schema.json")).unwrap(),
        "packet",
    )?;
    let data = if o.format == "json" {
        format!("{body}\n")
    } else {
        markdown(&body)
    };
    if let Some(path) = &o.out {
        ensure!(
            !Path::new(path).try_exists()?,
            "OUTPUT_EXISTS choose a new destination"
        );
    }
    if let Some(path) = &o.out {
        export(path, data.as_bytes())?;
    }
    if o.dry {
        print!("{data}");
        return Ok(0);
    }
    l.book.packets.push(Issued {
        body,
        context: row.context.clone(),
        at: stamp,
    });
    l.save(dir)?;
    if let Some(path) = &o.out {
        emit(&json!({"packetId":id,"saved":path}), true)
    } else {
        print!("{data}")
    }
    Ok(0)
}
pub fn request(o: &Options, p: &Project, s: &Snapshot, l: &mut Ledger, dir: &str) -> Result<u8> {
    ensure!(
        l.current == s.intent,
        "PLAN_REQUIRED confirm the reviewed plan"
    );
    let id = o
        .check
        .as_ref()
        .ok_or_else(|| invalid("request requires --check"))?;
    let (aliases, prompt) = p
        .ctx
        .human(id)
        .ok_or_else(|| invalid("HUMAN_ONLY select a human check"))?;
    let link = p
        .plan
        .links
        .iter()
        .find(|x| x.check == *id)
        .ok_or_else(|| invalid("unknown linked check"))?;
    ensure!(!s.dirty.contains(id), "DIRTY_INPUT {id}");
    let inputs: Vec<_> = aliases
        .iter()
        .map(|a| Input {
            alias: a.clone(),
            base: s.repos[a].base.clone(),
            candidate: s.repos[a].head.clone(),
        })
        .collect();
    let at = now();
    // Starting a new review retires the previous answer even on identical commits.
    if !o.dry {
        *l.epoch.get_mut(id).unwrap() += 1;
    }
    let key = l.key(s, id);
    let request_id = if o.dry {
        "PREVIEW".into()
    } else {
        format!("Q-{}", hash(&(&key, &at, l.generation)))
    };
    let body = json!({"version":2,"workspaceId":p.ctx.w.workspace_id,"changeId":o.id,"planRevision":p.plan.revision,"check":id,"inputs":inputs,"requestId":request_id});
    if !o.dry {
        l.book.requests.insert(
            id.clone(),
            Request {
                key,
                id: request_id,
                at: at.clone(),
            },
        );
        l.save(dir)?;
    }
    emit(
        &json!({"prompt":prompt,"criteria":link.criteria,"issuedAt":at,"response":body,"addFields":["actor","time","statement","outcome"]}),
        o.json,
    );
    Ok(0)
}
fn observe(o: &Options, p: &Project, s: &Snapshot, l: &mut Ledger, dir: &str) -> Result<u8> {
    let path = &o.observation;
    let x: Observation = decode(
        path,
        &read(path)?,
        include_str!("../schemas/observation-v2.schema.json"),
    )?;
    time_ok(&x.time)?;
    let id = &x.check;
    let (inputs, _) = p
        .ctx
        .human(id)
        .ok_or_else(|| invalid(format!("HUMAN_ONLY {id} choose a human check")))?;
    ensure!(
        p.plan.links.iter().any(|k| k.check == *id)
            && x.workspace_id == p.ctx.w.workspace_id
            && x.change_id == o.id
            && x.plan_revision == p.plan.revision,
        "OBSERVATION_CONTEXT {id} review plan"
    );
    ensure!(
        inputs.len() == x.inputs.len()
            && inputs.iter().all(|a| {
                let r = &s.repos[a];
                !r.dirty
                    && x.inputs
                        .iter()
                        .any(|i| i.alias == *a && i.base == r.base && i.candidate == r.head)
            }),
        "OBSERVATION_INPUT {id} supply exact clean inputs"
    );
    let key = l.key(s, id);
    let request = l
        .book
        .requests
        .get(id)
        .ok_or_else(|| invalid("STALE_REQUEST issue a new review request"))?;
    ensure!(
        request.key == key && x.request_id.as_ref() == Some(&request.id),
        "STALE_REQUEST {id} issue a fresh request"
    );
    // Review clients may only record whole UTC seconds.
    let seconds = |v: &str| {
        OffsetDateTime::parse(v, &Rfc3339)
            .map(|t| t.unix_timestamp())
            .map_err(|_| invalid("INVALID_TIME use UTC"))
    };
    ensure!(
        seconds(&x.time)? >= seconds(&request.at)?,
        "STALE_REQUEST answer predates request"
    );
    let duplicate = l
        .book
        .observations
        .iter()
        .any(|(k, v)| k == &key && v == &x);
    ensure!(
        duplicate || !l.book.observations.iter().any(|(k, _)| k == &key),
        "REQUEST_USED issue a new request to replace an answer"
    );
    let receipt = json!({"source":"human","check":id,"preview":o.dry,"duplicate":duplicate,"inputs":x.inputs});
    if !o.dry && !duplicate {
        l.book.observations.push((key, x));
        l.save(dir)?;
    }
    emit(&receipt, o.json);
    Ok(0)
}
pub fn handle(o: &Options, p: &Project, s: &Snapshot, dir: &str, l: &mut Ledger) -> Result<u8> {
    ensure!(
        l.current == s.intent,
        "PLAN_REQUIRED confirm current intent"
    );
    let outbound = o.cmd == "packet";
    let imported = !o.from.is_empty() || !o.observation.is_empty();
    ensure!(
        !imported
            || (o.from.is_empty() != o.observation.is_empty()
                && [
                    &o.repo,
                    &o.task,
                    &o.packet,
                    &o.head,
                    &o.notes,
                    &o.contributor,
                    &o.question
                ]
                .iter()
                .all(|x| x.is_empty())),
        "RECORD_MODE choose one file or direct mode"
    );
    if !o.observation.is_empty() {
        return observe(o, p, s, l, dir);
    }
    let schema = include_str!("../schemas/return.schema.json");
    let file: Option<Returned> = if o.from.is_empty() {
        None
    } else {
        Some(decode(&o.from, &read(&o.from)?, schema)?)
    };
    let (a, id) = file
        .as_ref()
        .map(|x| (&x.repo, &x.task_id))
        .unwrap_or((&o.repo, &o.task));
    let matches: Vec<_> = p
        .plan
        .tasks
        .iter()
        .filter(|t| t.repo == *a && (id.is_empty() || t.id == *id))
        .collect();
    ensure!(
        matches.len() == 1,
        "TASK_REQUIRED {a} {id} select a change repository and unambiguous --task"
    );
    let t = matches[0];
    let rows = progress(p, s, l);
    let row = &rows[&t.id];
    if outbound {
        return issue(o, p, s, l, dir, t, row);
    }
    let r = &s.repos[a];
    ensure!(!r.dirty, "DIRTY_INPUT {a}");
    let packet = row.packet_id.as_ref().ok_or_else(|| {
        invalid(format!(
            "OBSOLETE_PACKET {} issue after prerequisites",
            t.id
        ))
    })?;
    let body = &l
        .book
        .packets
        .iter()
        .rev()
        .find(|i| i.body["packetId"] == *packet)
        .unwrap()
        .body;
    let prior = l
        .book
        .returns
        .iter()
        .rev()
        .find(|(_, r)| r.task_id == t.id)
        .map(|(_, r)| r)
        .filter(|r| !r.questions.is_empty());
    let x = if let Some(x) = file.clone() {
        ensure!(
            prior.is_none_or(|r| *r == x),
            "RESOLUTION_REQUIRED resolve the question locally with --head HEAD and --notes"
        );
        x
    } else {
        ensure!(
            o.head == "HEAD" || o.head == r.head,
            "CANDIDATE {a} provide --head HEAD or current full commit"
        );
        ensure!(
            o.packet.is_empty() || o.packet == *packet,
            "OBSOLETE_PACKET {}",
            t.id
        );
        if prior.is_some() {
            ensure!(
                !o.notes.trim().is_empty(),
                "RESOLUTION_REQUIRED {} provide --notes explaining the answer",
                t.id
            );
        }
        let v = json!({"version":1,"workspaceId":p.ctx.w.workspace_id,"changeId":o.id,"planRevision":p.plan.revision,"taskId":t.id,"repo":a,"packetId":packet,"upstream":body["upstream"],"returnId":format!("R-{packet}"),"contributor":if o.contributor.is_empty(){&l.confirmations.last().unwrap().actor}else{&o.contributor},"notes":if o.notes.is_empty(){"Local operator attached a committed candidate."}else{&o.notes},"questions":if o.question.is_empty(){vec![]}else{vec![&o.question]},"candidate":r.head,"time":now()});
        decode("direct", &v.to_string(), schema)?
    };
    ensure!(
        x.workspace_id == p.ctx.w.workspace_id
            && x.change_id == o.id
            && x.plan_revision == p.plan.revision
            && x.packet_id == *packet
            && json!(x.upstream) == body["upstream"],
        "OBSOLETE_PACKET {a} {} compare current packet and plan",
        t.id
    );
    ensure!(
        x.candidate == r.head,
        "CANDIDATE {a} expected the current full commit"
    );
    time_ok(&x.time)?;
    git(
        &r.root,
        a,
        &[
            "merge-base",
            "--is-ancestor",
            body["base"].as_str().unwrap(),
            &r.head,
        ],
    )?;
    let old = l
        .book
        .returns
        .iter()
        .find(|(_, y)| y.return_id == x.return_id);
    if let Some((e, y)) = old {
        ensure!(
            *e == epoch(l, a) && *y == x,
            "RETURN_CONFLICT {} reissue before replacing",
            t.id
        );
    } else {
        ensure!(
            row.return_id.is_none(),
            "PACKET_USED {} reissue for a replacement",
            t.id
        );
    }
    let mut receipt = json!({"taskId":t.id,"packetId":packet,"returnId":x.return_id,"candidate":x.candidate,"duplicate":old.is_some(),"preview":o.dry,"questions":x.questions,"verified":false});
    if o.dry {
        receipt["returnTemplate"] = json!(&x);
    }
    if old.is_none() && !o.dry {
        if let Some(r) = prior {
            l.book.resolutions.push(Resolution {
                question_ids: question_ids(r),
                replacement: x.return_id.clone(),
                operator: l.confirmations.last().unwrap().actor.clone(),
                answer: x.notes.clone(),
                time: x.time.clone(),
            });
        }
        l.book.returns.push((epoch(l, a), x));
        l.save(dir)?;
    }
    emit(&receipt, o.json);
    Ok(0)
}
