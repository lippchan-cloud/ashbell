use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub const N: usize = 200;
pub const WEAPONS: [&str; 3] = ["守誓长剑", "逐风双刃", "断钟重锤"];
pub const ARTS: [&str; 3] = [
    "均衡 · 弹反回复生命",
    "迅捷 · 连击积攒怒气",
    "破甲 · 重击震慑更久",
];
pub const RELICS: [(&str, &str); 20] = [
    ("城门钥匙", "每次命中回复 2 点体力"),
    ("白鹿角", "翻滚减少 8 点体力消耗"),
    ("无声钟舌", "弹反窗口延长"),
    ("深海锚链", "弹反额外积攒怒气"),
    ("红线团", "多携带一瓶药剂"),
    ("熔炉铜心", "最大生命提高 15%"),
    ("灰衣佩印", "破势时回复生命"),
    ("墓园凿刀", "重击更容易破势"),
    ("盲者之书", "暴击率增加 12%"),
    ("破碎王冠", "开始战斗时怒气充盈"),
    ("不化冰", "受伤后无敌时间延长"),
    ("鲸油灯", "每波援军到来时回复生命"),
    ("铁匠护符", "生命不足一半时攻击增强"),
    ("月影弓弦", "飞弹反射伤害翻倍"),
    ("金枝宝石", "体力恢复更快"),
    ("星河王印", "裁决额外回复生命"),
    ("铸钟刻刀", "蓄力重击伤害提高 25%"),
    ("空白书页", "药剂同时补满体力和怒气"),
    ("归乡红巾", "翻滚后获得怒气"),
    ("王之遗嘱", "所有攻击伤害提高 30%"),
];
pub const STATS: [&str; 3] = ["力量", "体魄", "灵巧"];
#[derive(Clone, Copy)]
pub struct Chapter {
    pub act: &'static str,
    pub scene: usize,
    pub lord: &'static str,
    pub title: &'static str,
    pub story: &'static str,
}
pub fn chapters() -> Vec<Chapter> {
    let mut book = vec![];
    let mut c = Chapter {
        act: "",
        scene: 0,
        lord: "",
        title: "",
        story: "",
    };
    for s in include_str!("../assets/chronicle.txt").lines() {
        if let Some(header) = s.strip_prefix('#') {
            let mut h = header.split('|');
            c.act = h.next().unwrap();
            c.scene = h.next().unwrap().parse().unwrap();
            c.lord = h.next().unwrap();
        } else {
            (c.title, c.story) = s.split_once('|').unwrap();
            book.push(c);
        }
    }
    assert_eq!(book.len(), N);
    book
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Save {
    pub done: usize,
    pub weapon: usize,
    pub stats: [usize; 3],
    pub relic: usize,
    pub muted: bool,
    pub gentle: bool,
    pub still: bool,
}
impl Save {
    pub fn points(&self) -> usize {
        self.done - self.stats.iter().sum::<usize>()
    }
    pub fn level(&self) -> usize {
        self.done + 1
    }
    pub fn wears(&self, id: usize) -> bool {
        self.relic == id && id > 0
    }
    pub fn hp(&self) -> i32 {
        let base = 110 + self.done as i32 * 2 + self.stats[1] as i32 * 3;
        if self.wears(6) {
            base * 115 / 100
        } else {
            base
        }
    }
    pub fn flasks(&self) -> i32 {
        if self.wears(5) {
            3
        } else {
            2
        }
    }
    pub fn power(&self) -> f32 {
        21. + self.done as f32 * 0.43 + self.stats[0] as f32 * 0.52
    }
    pub fn agility(&self) -> f32 {
        1. + self.stats[2] as f32 / 140.
    }
    pub fn clear(&mut self, index: usize) -> bool {
        if index == self.done && index < N {
            self.done += 1;
            if self.done.is_multiple_of(10) {
                self.relic = self.done / 10;
            }
            true
        } else {
            false
        }
    }
    pub fn encode(&self) -> String {
        format!(
            "AB2 {} {} {} {} {} {} {} {} {}\n",
            self.done,
            self.weapon,
            self.stats[0],
            self.stats[1],
            self.stats[2],
            self.muted as u8,
            self.gentle as u8,
            self.still as u8,
            self.relic
        )
    }
    pub fn parse(data: &str) -> Option<Self> {
        let v = data
            .strip_prefix("AB2 ")?
            .split_whitespace()
            .map(str::parse::<usize>)
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        if v.len() != 9
            || v[8] > v[0] / 10
            || v[0] > N
            || v[1] >= 3
            || v[2..5].iter().any(|&x| x > N)
            || v[2..5].iter().sum::<usize>() > v[0]
            || v[5..8].iter().any(|&x| x > 1)
        {
            return None;
        }
        Some(Self {
            done: v[0],
            weapon: v[1],
            stats: [v[2], v[3], v[4]],
            muted: v[5] == 1,
            gentle: v[6] == 1,
            still: v[7] == 1,
            relic: v[8],
        })
    }
    pub fn path() -> PathBuf {
        let dir = if cfg!(windows) {
            std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
        } else {
            std::env::var_os("HOME").map(|p| PathBuf::from(p).join("Library/Application Support"))
        };
        dir.unwrap_or_else(std::env::temp_dir)
            .join("Ashbell")
            .join("campaign.save")
    }
    pub fn read(p: &Path) -> Self {
        [p.to_owned(), p.with_extension("bak")]
            .iter()
            .find_map(|f| fs::read_to_string(f).ok().and_then(|s| Self::parse(&s)))
            .unwrap_or_default()
    }
    pub fn write(&self, p: &Path) -> io::Result<()> {
        fs::create_dir_all(p.parent().unwrap())?;
        let temp = p.with_extension("tmp");
        fs::write(&temp, self.encode())?;
        if let Ok(old) = fs::read_to_string(p) {
            if Self::parse(&old).is_some() {
                fs::write(p.with_extension("bak"), old)?;
            }
        }
        fs::rename(temp, p)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn campaign() {
        let b = chapters();
        let mut names = std::collections::HashSet::new();
        for (i, c) in b.iter().enumerate() {
            assert!(names.insert(c.title) && !c.story.is_empty() && c.scene < 11);
            assert_eq!(b[i / 10 * 10].act, c.act);
        }
        assert_eq!(
            b.iter()
                .map(|c| c.lord)
                .collect::<std::collections::HashSet<_>>()
                .len(),
            20
        );
    }
    #[test]
    fn recovery() {
        let path = std::env::temp_dir().join(format!("ashbell-test-{}.save", std::process::id()));
        let mut s = Save::default();
        for n in 0..N {
            assert!(s.clear(n));
            assert!(!s.clear(n));
            s.stats[n % 3] += 1;
        }
        assert_eq!(s.points(), 0);
        s.write(&path).unwrap();
        s.write(&path).unwrap();
        fs::write(&path, "bad").unwrap();
        assert_eq!(Save::read(&path), s);
        assert!(Save::parse("AB2 201 3 0 1 0 1 1 0 0").is_none());
        fs::remove_file(&path).unwrap();
        fs::remove_file(path.with_extension("bak")).unwrap();
    }
}
