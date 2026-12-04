use crate::Vector2i;

#[derive(Clone)]
pub struct Grid<T> {
    items: Vec<T>,
    width: usize,
}

impl<T> Grid<T> {
    pub fn new(items: Vec<T>, width: usize) -> Self {
        Self { items, width }
    }

    pub fn get(&self, p: impl Into<Vector2i>) -> Option<&T> {
        self.get_index(p).map(|i| &self.items[i])
    }

    /// Returns Some if the position is within bounds
    pub fn get_index(&self, p: impl Into<Vector2i>) -> Option<usize> {
        let p = p.into();
        let x = usize::try_from(p.x).ok()?;
        let y = usize::try_from(p.y).ok()?;
        (x < self.width && y < self.height()).then(|| y * self.width + x)
    }

    fn height(&self) -> usize {
        self.items.len() / self.width
    }

    pub fn iter_row(&self, y: i64) -> impl Iterator<Item = (Vector2i, &T)> {
        let row = usize::try_from(y)
            .ok()
            .and_then(|y| self.items.get(y * self.width..(y + 1) * self.width))
            .unwrap_or_default();
        row.iter()
            .enumerate()
            .map(move |(x, item)| (Vector2i::new(x as i64, y), item))
    }

    pub fn iter_col(&self, x: i64) -> impl Iterator<Item = (Vector2i, &T)> {
        let col = usize::try_from(x)
            .ok()
            .filter(|&x| x < self.width)
            .map_or(&[][..], |x| &self.items[x..]);
        col.iter()
            .step_by(self.width)
            .enumerate()
            .map(move |(y, item)| (Vector2i::new(x, y as i64), item))
    }

    pub fn iter(&self) -> impl Iterator<Item = (Vector2i, &T)> {
        self.items.iter().enumerate().map(move |(i, item)| {
            (
                Vector2i::new((i % self.width) as i64, (i / self.width) as i64),
                item,
            )
        })
    }

    // fn coord(&self, i: usize) -> Vector2i {}
}
