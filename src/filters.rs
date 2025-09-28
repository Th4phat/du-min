use crate::models::{Node, Filters};

pub fn filter_keep(nodes: Vec<Node>, filters: &Filters) -> Vec<Node> {
    fn node_matches(n: &Node, filters: &Filters) -> bool {
        if filters.substr.is_none() && filters.regex.is_none() && filters.exts.is_empty() {
            return true;
        }
        let base = n.name.as_str();
        let base_no_slash = if base.ends_with('/') { &base[..base.len()-1] } else { base };
        if let Some(sub) = &filters.substr {
            if base_no_slash.to_lowercase().contains(sub) { return true; }
        }
        if let Some(re) = &filters.regex {
            if re.is_match(base_no_slash) { return true; }
        }
        if !filters.exts.is_empty() {
            if let Some(ext) = n.path.extension().and_then(|s| s.to_str()) {
                let ext_low = ext.to_ascii_lowercase();
                if filters.exts.iter().any(|e| *e == ext_low) { return true; }
            }
        }
        false
    }

    fn recur(mut n: Node, f: &Filters) -> Option<Node> {
        if n.is_dir {
            let keep_self_dir = node_matches(&n, f);
            let processed_children: Vec<Node> = n.children.drain(..)
                .filter_map(|c| recur(c, f))
                .collect();
            let keep_self = keep_self_dir || !processed_children.is_empty();
            if keep_self {
                let mut n = n;
                n.children = processed_children;
                Some(n)
            } else {
                None
            }
        } else {
            node_matches(&n, f).then_some(n)
        }
    }

    nodes.into_iter().filter_map(|n| recur(n, filters)).collect()
}