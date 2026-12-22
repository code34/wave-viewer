//! Acyclic patch graph. Each image stage has one upstream image.
//! Every output can drive any input. The output converter is a sink.
const IMAGE: [usize; 7] = [12, 6, 7, 8, 10, 9, 11];
const CONTROL: [(usize, usize); 10] = [
    (0, 1),
    (1, 2),
    (2, 3),
    (1, 5),
    (3, 5),
    (4, 5),
    (1, 7),
    (3, 7),
    (4, 7),
    (5, 7),
];
#[derive(Clone)]
pub struct Patch {
    pub edges: Vec<(usize, usize)>,
    pub selected: Option<usize>,
}
impl Default for Patch {
    fn default() -> Self {
        Self {
            edges: vec![(12, 11)],
            selected: None,
        }
    }
}
impl Patch {
    pub fn example() -> Self {
        let mut p = Self::default();
        p.edges.clear();
        p.edges.extend(IMAGE.windows(2).map(|w| (w[0], w[1])));
        p.edges.extend_from_slice(&CONTROL[..6]);
        p.edges.push((5, 7));
        p
    }
    pub fn has(&self, a: usize, b: usize) -> bool {
        self.edges.contains(&(a, b))
    }
    pub fn valid(a: usize, b: usize) -> bool {
        a < 29 && b < 29 && a != b && a != 11
    }
    pub fn accepts(&self, a: usize, b: usize) -> bool {
        if !Self::valid(a, b) {
            return false;
        }
        let mut visited = [false; 29];
        let mut stack = vec![b];
        while let Some(node) = stack.pop() {
            if node == a {
                return false;
            }
            if visited[node] {
                continue;
            }
            visited[node] = true;
            stack.extend(
                self.edges
                    .iter()
                    .filter(|&&(s, _)| s == node)
                    .map(|&(_, d)| d),
            );
        }
        true
    }
    pub fn toggle(&mut self, a: usize, b: usize) {
        if self.has(a, b) {
            self.edges.retain(|&edge| edge != (a, b));
            return;
        }
        if !self.accepts(a, b) {
            return;
        }
        self.edges
            .retain(|&(s, d)| d != b || b == 5 || (matches!(b, 7 | 27 | 28) && (s < 6) != (a < 6)));
        self.edges.push((a, b));
    }
    pub fn order(&self) -> Vec<usize> {
        fn visit(graph: &Patch, n: usize, seen: &mut [bool; 29], order: &mut Vec<usize>) {
            if seen[n] {
                return;
            }
            seen[n] = true;
            for &(s, d) in &graph.edges {
                if d == n {
                    visit(graph, s, seen, order)
                }
            }
            order.push(n);
        }
        let mut order = vec![];
        let mut seen = [false; 29];
        for i in 0..29 {
            visit(self, i, &mut seen, &mut order)
        }
        order
    } // Validate the replacement on a copy so a rejected drop leaves the live graph intact.
    pub fn rerouted(&self, old: (usize, usize), new: (usize, usize)) -> Option<Self> {
        if !self.edges.contains(&old) || self.edges.contains(&new) || !Self::valid(new.0, new.1) {
            return None;
        }
        let mut next = self.clone();
        next.edges.retain(|e| *e != old);
        next.toggle(new.0, new.1);
        next.edges.contains(&new).then_some(next)
    }
    pub fn path(&self) -> Vec<usize> {
        self.path_to(11)
    }
    pub fn path_to(&self, mut node: usize) -> Vec<usize> {
        let mut nodes = vec![node];
        while node >= 6 && node != 12 {
            let Some(&(src, _)) = self
                .edges
                .iter()
                .filter(|&&(_, d)| d == node)
                .max_by_key(|&&(s, _)| s >= 6)
            else {
                return vec![];
            };
            nodes.push(src);
            node = src;
        }
        nodes.reverse();
        nodes
    }
    pub fn probes(&self) -> Vec<Vec<usize>> {
        let mut branches = vec![];
        for &(s, d) in &self.edges {
            if s >= 6 && (d < 6 || d == 12) {
                let path = self.path_to(s);
                if !path.is_empty() && !branches.contains(&path) {
                    branches.push(path)
                }
            }
        }
        branches
    }
    pub fn remove(&mut self, id: usize) {
        let upstream = self
            .edges
            .iter()
            .filter(|&&(_, d)| d == id && id >= 6 && id != 12)
            .max_by_key(|&&(s, _)| s >= 6)
            .map(|&(s, _)| s);
        let destinations: Vec<_> = self
            .edges
            .iter()
            .filter(|&&(s, _)| s == id)
            .map(|&(_, d)| d)
            .collect();
        self.edges.retain(|&(s, d)| s != id && d != id);
        if let Some(src) = upstream {
            for dest in destinations {
                if self.accepts(src, dest) && !self.has(src, dest) {
                    self.edges.push((src, dest));
                }
            }
        }
        self.selected = None;
    }
    pub fn insert_or_remove(&mut self, i: usize) {
        if !(6..=10).contains(&i) && !(13..=28).contains(&i) {
            return;
        }
        let path = self.path();
        if path.contains(&i) {
            let cv: Vec<_> = self
                .edges
                .iter()
                .filter(|&&(s, d)| s < 6 && d == i)
                .copied()
                .collect();
            self.remove(i);
            self.edges.extend(cv);
        } else {
            let last = path.iter().rev().nth(1).copied().unwrap_or(12);
            if !self.accepts(last, i) {
                return;
            }
            self.edges.retain(|&(s, d)| {
                d != 11 && (d != i || (matches!(i, 7 | 27 | 28) && s < 6 && last >= 6))
            });
            self.edges.extend([(last, i), (i, 11)]);
        }
        self.selected = None;
    }
}

#[test]
fn closing_effect_preserves_chain() {
    let mut p = Patch::example();
    p.insert_or_remove(14);
    p.remove(9);
    assert_eq!(p.path(), [12, 6, 7, 8, 10, 14, 11]);
    p.remove(7);
    assert!(p.has(6, 8) && !p.has(5, 7));
    p.remove(14);
    assert!(p.has(10, 11));
}
