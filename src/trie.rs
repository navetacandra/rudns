use std::collections::HashMap;

pub struct Node {
    pub end: bool,
    pub children: HashMap<String, Node>,
}

impl Node {
    fn check(&self) -> (bool, bool) {
        let mut current = false;
        let mut wildcard = false;

        if let Some(wc) = self.children.get("*") {
            if wc.end { wildcard = true; }
        }

        if self.end { current = true; }
        (current, wildcard)
    }
}

pub struct Trie {
    pub node: HashMap<String, Node>
}

impl Trie {
    pub fn add(&mut self, domain: &str) {
        let mut segments: Vec<&str> = domain.split(".").collect();
        segments.reverse();

        let mut cursor = 0;
        let mut node = self.node
            .entry(segments[cursor].to_string())
            .or_insert(Node{end: segments.len() == 1, children: HashMap::new()});
        cursor += 1;

        loop {
            if cursor >= segments.len() {
                break;
            }
            let end = cursor == segments.len() - 1;

            node = node.children
                .entry(segments[cursor].to_string())
                .or_insert(Node{end: end, children: HashMap::new()});
            cursor += 1;
        }
    }

    pub fn search(&self, domain: String) -> bool {
        let mut segments: Vec<&str> = domain.split(".").collect();
        segments.reverse();

        let tld_only = segments.len() == 0;
        let mut cursor = 0;
        let mut node: &Node;

        if let Some(tld) = self.node.get(segments[cursor]) {
            node = tld;
            let (curr, wild) = node.check();
            if (tld_only && curr) || (!tld_only && wild) {
                return true
            }
        } else {
            return false;
        }
        cursor += 1;

        loop {
            if cursor >= segments.len() {
                break;
            }

            let end = cursor == segments.len() - 1;
            if let Some(child) = node.children.get(segments[cursor]) {
                let (curr, wild) = child.check();
                if (end && curr) || (!end && wild) {
                    return true
                }

                node = child;
            }
            cursor += 1;
        }
        false
    }
}
