use crate::{
    model::*,
    native::Views,
    server::{self, Session},
};
use serde_json::{json, Value};
use std::collections::BTreeMap;
pub struct App {
    cfg: Config,
    sessions: BTreeMap<u64, Session>,
    preparing: BTreeMap<u64, Session>,
    offers: BTreeMap<u64, crate::retrieve::Offer>,
}
impl App {
    pub fn new() -> Result<Self> {
        let cfg = Config::load()?;
        server::clean_stale();
        Ok(Self {
            cfg,
            sessions: BTreeMap::new(),
            preparing: BTreeMap::new(),
            offers: BTreeMap::new(),
        })
    }
    pub fn dark(&self) -> bool {
        self.cfg.theme.dark(crate::native::system_dark())
    }
    fn update(&mut self, cfg: Config, v: &Views) -> Result<()> {
        cfg.persist()?;
        self.cfg = cfg;
        v.send(self.cfg.state());
        Ok(())
    }
    fn stop(&mut self, v: &mut Views, id: u64) {
        if v.active == id {
            v.hide()
        }
        self.preparing.remove(&id);
        self.offers.remove(&id);
        self.sessions.remove(&id);
        v.send(json!({"type":"state","id":id,"status":"off"}));
    }
    fn busy(&self, id: u64) -> bool {
        self.sessions.contains_key(&id) || self.preparing.contains_key(&id)
    }
    fn publish(&self, v: &Views, id: u64) {
        let mut state = self.sessions.get(&id).map(|s| s.status(id));
        if let Some(next) = self.preparing.get(&id) {
            if let Some(active) = state.as_mut() {
                active["pending"] = next.status(id)
            } else {
                state = Some(next.status(id))
            }
        }
        v.send(state.unwrap_or_else(|| json!({"type":"state","id":id,"status":"off"})));
    }
    fn reject(&mut self, v: &Views, id: u64, hash: &str, error: String, session: Option<&Session>) {
        let log = session.map(Session::log).unwrap_or_default();
        let offer = if matches!(error.as_str(), "partial" | "fetchFailed") {
            session.and_then(Session::offer)
        } else {
            None
        };
        let issue = json!({"type":"state","status":"failed","id":id,"hash":hash,"error":error,"log":log,"offer":offer});
        if let Some(o) = offer {
            self.offers.insert(id, o);
        }
        if let Some(active) = self.sessions.get(&id) {
            let mut state = active.status(id);
            state["issue"] = issue;
            v.send(state)
        } else {
            v.send(issue)
        }
    }
    fn launch(&mut self, v: &Views, id: u64, hash: &str, download: bool) -> Result<()> {
        self.cfg.get(id)?;
        if !hash.is_empty() && !valid_hash(hash) {
            return Err("badRevision".into());
        }
        let consent = if download {
            Some(
                self.offers
                    .remove(&id)
                    .filter(|o| o.hash == hash)
                    .ok_or("retryOffer")?,
            )
        } else {
            self.offers.remove(&id);
            None
        };
        if self.preparing.get(&id).is_some_and(|s| s.hash == hash) {
            self.publish(v, id);
            return Ok(());
        }
        self.preparing.remove(&id);
        if let Some(active) = self.sessions.get_mut(&id).filter(|s| s.hash == hash) {
            active.resume();
            self.publish(v, id);
            return Ok(());
        }
        match Session::prepare(&self.cfg, id, hash, consent) {
            Ok(next) => {
                self.preparing.insert(id, next);
                self.publish(v, id)
            }
            Err(e) => self.reject(v, id, hash, e.to_string(), None),
        }
        Ok(())
    }
    fn ids(&self) -> std::collections::BTreeSet<u64> {
        self.sessions
            .keys()
            .chain(self.preparing.keys())
            .copied()
            .collect()
    }
    pub fn dispatch(&mut self, v: &mut Views, m: &Value) -> Result<()> {
        let id = m["id"].as_u64().unwrap_or_default();
        let action = m["action"].as_str().unwrap_or_default();
        let string = |key: &str| m[key].as_str().unwrap_or_default().to_owned();
        match action {
            "" => v.send(m),
            "ready" => {
                v.send(self.cfg.state());
                for i in self.ids() {
                    self.publish(v, i)
                }
            }
            "choose" => {
                let field = string("field");
                let f = rfd::FileDialog::new();
                let path = if field == "root" {
                    f.pick_folder()
                } else {
                    f.add_filter("Windows", &["exe"]).pick_file()
                };
                if let Some(p) = path {
                    v.send(json!({"type":"chosen","path":p,"field":field}))
                }
            }
            "save" => {
                let mut c = self.cfg.clone();
                let p: Project = serde_json::from_value(m["project"].clone())?;
                if self.busy(p.id) {
                    return Err("stopFirst".into());
                }
                let pid = c.save_project(p)?;
                self.offers.remove(&pid);
                self.update(c, v)?;
                v.send(json!({"type":"saved","id":pid}))
            }
            "prefs" => {
                let mut c = self.cfg.clone();
                c.lang = if string("lang") == "en" { "en" } else { "cs" }.into();
                c.theme = serde_json::from_value(m["theme"].clone()).unwrap_or_default();
                c.node = string("node");
                c.git = string("git");
                for (name, path) in [("node", &c.node), ("git", &c.git)] {
                    if !path.is_empty()
                        && (!std::path::Path::new(path).is_file()
                            || !path.to_lowercase().ends_with(&format!("\\{name}.exe")))
                    {
                        return Err(format!("need-{name}").into());
                    }
                }
                self.update(c, v)?;
                v.send(json!({"type":"saved"}));
            }
            "remove" => {
                if self.busy(id) {
                    return Err("stopFirst".into());
                }
                let mut c = self.cfg.clone();
                c.projects.retain(|p| p.id != id);
                c.favorites.remove(&id);
                self.offers.remove(&id);
                self.update(c, v)?;
                v.send(json!({"type":"saved"}))
            }
            "favorite" => {
                let mut c = self.cfg.clone();
                c.set_favorite(id, &string("hash"), m["enabled"] == true)?;
                c.persist()?;
                self.cfg = c;
                v.send(json!({"type":"favorites","id":id,"favorites":self.cfg.favorites.get(&id)}))
            }
            "changes" => {
                let p = self.cfg.get(id)?.clone();
                let g = self.cfg.git.clone();
                let hash = string("hash");
                let parent = string("parent");
                let tx = v.tx.clone();
                std::thread::spawn(move || {
                    let mut msg = json!({"type":"changes","id":id,"hash":hash,"parent":parent});
                    match changed_files(&p, &g, &hash, &parent) {
                        Ok(data) => msg["files"] = data,
                        Err(e) => msg["error"] = json!(e.to_string()),
                    }
                    let _ = tx.send(msg);
                });
            }
            "history" => {
                let p = self.cfg.get(id)?.clone();
                let g = self.cfg.git.clone();
                let tx = v.tx.clone();
                std::thread::spawn(move || {
                    let data = history(&p, &g).unwrap_or_else(
                        |e| json!({"type":"history","id":id,"error":e.to_string(),"commits":[]}),
                    );
                    let _ = tx.send(data);
                });
            }
            "run" | "retrieve" => self.launch(v, id, &string("hash"), action == "retrieve")?,
            "cancelSwitch" => {
                self.preparing.remove(&id);
                self.offers.remove(&id);
                self.publish(v, id)
            }
            "pause" => {
                if let Some(s) = self.sessions.get_mut(&id) {
                    s.pause()?;
                    if v.active == id {
                        v.hide()
                    }
                    self.publish(v, id)
                }
            }
            "stop" => self.stop(v, id),
            "stopAll" => {
                for key in self.ids() {
                    self.stop(v, key)
                }
            }
            "log" => {
                if let Some(s) = self.preparing.get(&id).or_else(|| self.sessions.get(&id)) {
                    v.send(json!({"type":"log","id":id,"log":s.log()}))
                }
            }
            "hide" => v.hide(),
            "visit" => {
                if let Some(s) = self.sessions.get(&id) {
                    if s.state == "running" {
                        v.visit(id, s.port, &string("path"))?
                    }
                }
            }
            _ => v.controls(m)?,
        }
        Ok(())
    }
    pub fn timer_ms(&self, fullscreen: bool) -> Option<u32> {
        if fullscreen || !self.preparing.is_empty() {
            Some(80)
        } else if !self.sessions.is_empty() {
            Some(1000)
        } else {
            None
        }
    }
    pub fn poll(&mut self, v: &mut Views) {
        for id in self.ids() {
            if let Some(Err(error)) = self.sessions.get_mut(&id).map(Session::tick) {
                if v.active == id {
                    v.hide()
                }
                let last = self.sessions.remove(&id).unwrap();
                if self.preparing.contains_key(&id) {
                    self.publish(v, id)
                } else {
                    self.reject(v, id, &last.hash, error.to_string(), Some(&last))
                }
            }
            if let Some(result) = self.preparing.get_mut(&id).map(Session::tick) {
                match result {
                    Ok(false) => {}
                    Err(error) => {
                        let rejected = self.preparing.remove(&id).unwrap();
                        self.reject(v, id, &rejected.hash, error.to_string(), Some(&rejected));
                    }
                    Ok(true) => {
                        if self.preparing[&id].state == "running" {
                            if v.active == id {
                                v.hide()
                            }
                            let next = self.preparing.remove(&id).unwrap();
                            self.sessions.insert(id, next);
                        }
                        self.publish(v, id);
                    }
                }
            }
        }
    }
}
