#[derive(Clone)]
pub struct Grid<T> {
    items: Vec<T>,
    width: usize,
}

impl<T> Grid<T> {
    pub fn new(items: Vec<T>, width: usize) -> Self {
        Self { items, width }
    }

    pub fn get(&self, (x, y): (i64, i64)) -> Option<&T> {
        self.get_index((x, y)).map(|i| self.items.get(i).unwrap())
    }

    /// Returns Some if the index is within bounds
    pub fn get_index(&self, (x, y): (i64, i64)) -> Option<usize> {
        let x = usize::try_from(x).ok()?;
        let y = usize::try_from(y).ok()?;
        (x < self.width && y < self.height()).then(|| y * self.width + x)
    }

    fn height(&self) -> usize {
        self.items.len() / self.width
    }

    pub fn iter_row(&self, y: usize) -> impl Iterator<Item = (usize, usize, &T)> {
        self.items[y * self.width..(y + 1) * self.width]
            .iter()
            .enumerate()
            .map(move |(x, item)| (x, y, item))
    }

    pub fn iter_col(&self, x: usize) -> impl Iterator<Item = (usize, usize, &T)> {
        self.items[x..]
            .iter()
            .step_by(self.width)
            .enumerate()
            .map(move |(y, item)| (x, y, item))
    }

    pub fn iter(&self) -> impl Iterator<Item = (usize, usize, &T)> {
        let width = self.width;
        self.items
            .iter()
            .enumerate()
            .map(move |(i, item)| (i % width, i / width, item))
    }
}
