use crate::command::{MAX_COUNT, MAX_LEVEL, added_npc_ids};
pub const HELP: &str = "/lan <en|jp|cn>
/help
/h [h]
/spawn <id|random|1-5> [lvN] [xN]
/spawn set <1-5>
/spawn <1-5> cl
/spawn god|allc [on|off]
/give set <element|cl>
/npc <index|all|cl>
/art <part> main|sub <stat> [value]
/artifact <part> main <stat>
/artifact <part> sub <stat> <value>
/<id> [part|all] <main> <sub1> <sub2> <sub3> <sub4>
/cl <c|w|a|i>
/uid <text|reset|default>
/scr <1-5>
/spam
/quest [status|id|sub id|talk|next|stop]
/give <id> [rN] [lvN] [xN]
/give alli|alla max
/give allw [rN|max]
/give allc max
/give [allc|team|active] cN
/god on|off
/kill [all]
/er full|on|off
/energy full|on|off
/st full|on|off
/skc on|off
/sk con on|off
/dps on|off
/status [cl|ccc|statN ...]
/pos
/tp x y z [scene]
/teleport x y z [scene]
/warp <scene|dff>";
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    #[default]
    En,
    Jp,
    Cn,
}
impl Language {
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Jp => "jp",
            Self::Cn => "cn",
        }
    }
    pub fn parse(v: &str) -> Option<Self> {
        [Self::En, Self::Jp, Self::Cn]
            .into_iter()
            .find(|l| l.code().eq_ignore_ascii_case(v))
    }
    pub fn msg(self, key: &str) -> String {
        include_str!("chat.tsv")
            .lines()
            .find_map(|line| {
                let (name, cols) = line.split_once('\t')?;
                if name == key {
                    cols.split('\t').nth(self as usize)
                } else {
                    None
                }
            })
            .expect(key)
            .to_owned()
    }
    pub fn render(self, key: &str, args: &[(&str, String)]) -> String {
        args.iter()
            .fold(self.msg(key), |s, (k, v)| s.replace(&format!("{{{k}}}"), v))
    }
    pub fn toggle(self, key: &str, on: bool) -> String {
        let mut s = self.msg(key);
        if let Some((_, v)) = s.split_once('{')
            && let Some((a, b)) = v.trim_end_matches('}').split_once('/')
        {
            s = s.replace(&format!("{{{a}/{b}}}"), if on { a } else { b });
        }
        s
    }
    pub fn select(self, text: &str) -> (Self, String) {
        let mut words = text.split_whitespace().skip(1);
        let Some(arg) = words.next() else {
            return (self, self.msg("current"));
        };
        if words.next().is_some() {
            return (self, self.error(text, "syntax"));
        }
        match Self::parse(arg) {
            None => (self, self.render("unsupported", &[("arg", arg.into())])),
            Some(l) if l == self => (self, self.msg("same")),
            Some(l) => (l, l.msg("current")),
        }
    }
    pub fn range(self, min: i64, max: i64) -> String {
        self.render("range", &[("min", min.to_string()), ("max", max.to_string())])
    }
    pub fn error(self, text: &str, reason: &str) -> String {
        let lower = text.to_ascii_lowercase();
        let mut words = lower.split_whitespace();
        let verb = words.next().unwrap_or("");
        let args: Vec<_> = words.collect();
        match reason {
            "limit" | "unavailable" | "length" => return self.msg(reason),
            "empty" => {
                return self.render("empty", &[("slot", args.first().copied().unwrap_or_default().into())]);
            }
            _ => {}
        }
        if verb == "/uid" && !args.is_empty() {
            return self.msg("invalid");
        }
        if verb == "/dps" && args.first() == Some(&"enemy") {
            return self.msg("disabled");
        }
        for (i, arg) in args.iter().enumerate() {
            let (number, min, max) = match verb {
                "/spawn" if i == 1 && args[0] == "set" => (*arg, 1, 5),
                "/spawn" if i == 0 && args.get(1) == Some(&"cl") => (*arg, 1, 5),
                "/scr" => (*arg, 1, 5),
                "/npc" => (*arg, 1, added_npc_ids().len() as i64),
                "/spawn" | "/give" if arg.starts_with("lv") => {
                    (&arg[2..], 1, if verb == "/spawn" { MAX_LEVEL as i64 } else { 90 })
                }
                "/spawn" if arg.starts_with('x') => (&arg[1..], 1, MAX_COUNT as i64),
                "/give" if arg.starts_with('x') && args.iter().any(|a| a.starts_with('r')) => (&arg[1..], 1, 100),
                "/give" if arg.starts_with('x') => (&arg[1..], 1, u32::MAX as i64),
                "/give" if arg.starts_with('c') => (&arg[1..], 0, 6),
                "/tp" | "/teleport" if i < 3 => (
                    *arg,
                    -(crate::MAX_TRANSFORM_COMPONENT as i64),
                    crate::MAX_TRANSFORM_COMPONENT as i64,
                ),
                _ => continue,
            };
            if number.parse::<f64>().is_ok_and(|v| v < min as f64 || v > max as f64) {
                return self.range(min, max);
            }
        }
        let mut usage = HELP
            .lines()
            .filter(|s| s.split_whitespace().next() == Some(verb))
            .collect::<Vec<_>>()
            .join("\n");
        if verb.trim_start_matches('/').parse::<u32>().is_ok() {
            usage = HELP.lines().find(|s| s.starts_with("/<")).unwrap().into()
        }
        if usage.is_empty() {
            self.msg("disabled")
        } else {
            self.render("syntax", &[("usage", usage)])
        }
    }
}
pub fn chunks(mut text: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        if text.is_empty() {
            return None;
        }
        let end = text.floor_char_boundary(crate::command::MAX_TEXT_BYTES);
        let (head, tail) = text.split_at(end);
        text = tail;
        Some(head)
    })
}
