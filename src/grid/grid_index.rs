use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GridIndex {
    pub i: i32,
    pub j: i32,
    pub k: i32,
}

impl GridIndex {
    pub fn new(i: i32, j: i32, k: i32) -> Self {
        GridIndex { i, j, k }
    }
}

impl PartialOrd for GridIndex {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for GridIndex {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.i.cmp(&other.i) {
            Ordering::Equal => match self.j.cmp(&other.j) {
                Ordering::Equal => self.k.cmp(&other.k),
                ord => ord,
            },
            ord => ord,
        }
    }
}

impl std::fmt::Display for GridIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}, {}, {}]", self.i, self.j, self.k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grid_index_ordering() {
        let idx1 = GridIndex::new(0, 0, 0);
        let idx2 = GridIndex::new(0, 0, 1);
        let idx3 = GridIndex::new(0, 1, 0);
        let idx4 = GridIndex::new(1, 0, 0);

        assert!(idx1 < idx2);
        assert!(idx1 < idx3);
        assert!(idx1 < idx4);
        assert!(idx2 < idx3);
    }
}
