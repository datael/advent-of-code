use std::{
    cmp::{Ordering, Reverse},
    collections::{BinaryHeap, HashMap, HashSet},
    fmt::{self, Write},
    str::Lines,
};

use crate::{Direction, Offset};

type Offset2D = Offset<isize, 2>;

#[derive(PartialEq, Eq, Clone, Hash)]
pub struct Grid<T> {
    pub width: isize,
    pub height: isize,
    pub tiles: Vec<T>,
}

impl<T> Grid<T> {
    pub fn new_with_dimensions(width: isize, height: isize, default_value: T) -> Self
    where
        T: Copy,
    {
        Grid {
            width,
            height,
            tiles: vec![default_value; width.cast_unsigned() * height.cast_unsigned()],
        }
    }
}

impl<T> fmt::Debug for Grid<T>
where
    for<'a> &'a T: Into<char>,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Grid")
            .field("width", &self.width)
            .field("height", &self.height)
            .finish()?;

        for (i, square) in self.tiles.iter().enumerate() {
            if i % self.width.cast_unsigned() == 0 {
                f.write_char('\n')?;
            }
            f.write_char(square.into())?;
        }

        Ok(())
    }
}

impl<T> From<&str> for Grid<T>
where
    T: From<char>,
{
    fn from(value: &str) -> Self {
        let height = value.lines().count();
        let width = value.lines().next().map_or(0, str::len);

        let mut grid = Grid {
            width: width.cast_signed(),
            height: height.cast_signed(),
            tiles: Vec::with_capacity(width * height),
        };

        for line in value.lines() {
            for c in line.chars() {
                let tile = T::from(c);

                grid.tiles.push(tile);
            }
        }

        grid
    }
}

impl<T> From<Lines<'_>> for Grid<T>
where
    T: From<char>,
{
    fn from(value: Lines<'_>) -> Self {
        let mut tiles = Vec::new();
        let mut height = 0;
        let mut width = 0;

        for line in value {
            for c in line.chars() {
                let tile = T::from(c);

                tiles.push(tile);
            }

            if height == 0 {
                width = tiles.len().cast_signed();
            }

            height += 1;
        }

        Self {
            width,
            height,
            tiles,
        }
    }
}

impl<T> Grid<T> {
    #[must_use]
    pub fn is_on_grid(&self, Offset::<isize, 2>([x, y]): Offset2D) -> bool {
        0 <= x && x < self.width && 0 <= y && y < self.height
    }

    #[must_use]
    pub fn get_tile_at(&self, offset: Offset2D) -> Option<&T> {
        let index = self.to_index(offset)?;
        Some(&self.tiles[index])
    }

    #[must_use]
    pub fn get_tile_at_unchecked(&self, offset: Offset2D) -> &T {
        debug_assert!(self.is_on_grid(offset));

        let index = self.to_index_unchecked(offset);
        &self.tiles[index]
    }

    #[must_use]
    pub fn get_tile_at_mut(&mut self, offset: Offset2D) -> Option<&mut T> {
        let index = self.to_index(offset)?;
        Some(&mut self.tiles[index])
    }

    #[must_use]
    pub fn get_tile_at_mut_unchecked(&mut self, offset: Offset2D) -> &mut T {
        debug_assert!(self.is_on_grid(offset));

        let index = self.to_index_unchecked(offset);
        &mut self.tiles[index]
    }

    #[must_use]
    fn to_index(&self, offset: Offset2D) -> Option<usize> {
        if self.is_on_grid(offset) {
            Some(self.to_index_unchecked(offset))
        } else {
            None
        }
    }

    #[must_use]
    fn to_index_unchecked(&self, offset: Offset2D) -> usize {
        debug_assert!(self.is_on_grid(offset));

        (offset[1] * self.width + offset[0]).cast_unsigned()
    }

    /// ```
    /// # use advent_of_code_2026_lib::{Grid, Offset};
    ///
    /// let grid = Grid::<char>::from("12\n34\n");
    /// assert_eq!(grid.iter_offsets().collect::<Vec<_>>(), vec![
    ///     Offset::<isize, 2>([0, 0]),
    ///     Offset::<isize, 2>([1, 0]),
    ///     Offset::<isize, 2>([0, 1]),
    ///     Offset::<isize, 2>([1, 1]),
    /// ]);
    ///
    /// let grid = Grid::<char>::from("");
    /// assert_eq!(grid.iter_offsets().collect::<Vec<_>>(), vec![]);
    /// ```
    #[must_use]
    pub fn iter_offsets(&self) -> GridOffsetIter<'_, T> {
        GridOffsetIter {
            grid: self,
            next: Offset::<isize, 2>([0, 0]),
        }
    }

    /// ```
    /// # use advent_of_code_2026_lib::{Grid, Offset};
    ///
    /// let grid = Grid::<char>::from("123\n456\n789\n");
    /// assert_eq!(grid.iter_surrounding(Offset::<isize, 2>([1, 1])).collect::<Vec<_>>(), vec![
    ///     Offset::<isize, 2>([0, 0]),
    ///     Offset::<isize, 2>([1, 0]),
    ///     Offset::<isize, 2>([2, 0]),
    ///     Offset::<isize, 2>([0, 1]),
    ///     Offset::<isize, 2>([2, 1]),
    ///     Offset::<isize, 2>([0, 2]),
    ///     Offset::<isize, 2>([1, 2]),
    ///     Offset::<isize, 2>([2, 2]),
    /// ]);
    ///
    /// assert_eq!(grid.iter_surrounding(Offset::<isize, 2>([0, 0])).collect::<Vec<_>>(), vec![
    ///     Offset::<isize, 2>([1, 0]),
    ///     Offset::<isize, 2>([0, 1]),
    ///     Offset::<isize, 2>([1, 1]),
    /// ]);
    ///
    /// let grid = Grid::<char>::from("");
    /// assert_eq!(grid.iter_surrounding(Offset::<isize, 2>([1, 1])).collect::<Vec<_>>(), vec![]);
    /// ```
    pub fn iter_surrounding(&self, origin: Offset2D) -> impl Iterator<Item = Offset2D> {
        (origin[1] - 1..=origin[1] + 1)
            .flat_map(move |y| {
                (origin[0] - 1..=origin[0] + 1).map(move |x| Offset::<isize, 2>([x, y]))
            })
            .filter(move |o| self.is_on_grid(*o) && *o != origin)
    }

    /// ```
    /// # use advent_of_code_2026_lib::{Grid, Offset};
    ///
    /// let grid = Grid::<char>::from("122\n333\n");
    /// assert_eq!(grid.count_matching(|&c| c == '1'), 1);
    /// assert_eq!(grid.count_matching(|&c| c == '2'), 2);
    /// assert_eq!(grid.count_matching(|&c| c == '3'), 3);
    /// ```
    #[must_use]
    pub fn count_matching<P>(&self, mut predicate: P) -> usize
    where
        P: FnMut(&T) -> bool,
    {
        self.tiles.iter().filter(|&t| predicate(t)).count()
    }

    /// ```
    /// # use advent_of_code_2026_lib::{Grid, Offset};
    ///
    /// let grid = Grid::<char>::from("122\n333\n456\n");
    /// assert_eq!(grid.find_first_offset_of(&'0'), None);
    /// assert_eq!(grid.find_first_offset_of(&'1'), Some(Offset::<isize, 2>([0, 0])));
    /// assert_eq!(grid.find_first_offset_of(&'2'), Some(Offset::<isize, 2>([1, 0])));
    /// assert_eq!(grid.find_first_offset_of(&'3'), Some(Offset::<isize, 2>([0, 1])));
    /// assert_eq!(grid.find_first_offset_of(&'4'), Some(Offset::<isize, 2>([0, 2])));
    /// assert_eq!(grid.find_first_offset_of(&'5'), Some(Offset::<isize, 2>([1, 2])));
    /// assert_eq!(grid.find_first_offset_of(&'6'), Some(Offset::<isize, 2>([2, 2])));
    /// ```
    #[must_use]
    pub fn find_first_offset_of(&self, needle: &T) -> Option<Offset2D>
    where
        T: Eq,
    {
        self.tiles
            .iter()
            .position(|hay| hay == needle)
            .map(|index| {
                Offset::<isize, 2>([
                    index.cast_signed() % self.width,
                    index.cast_signed() / self.width,
                ])
            })
    }
}

impl<'grid, T> IntoIterator for &'grid Grid<T> {
    type Item = Offset2D;
    type IntoIter = GridOffsetIter<'grid, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'grid, T> Grid<T> {
    fn iter(&'grid self) -> GridOffsetIter<'grid, T> {
        self.iter_offsets()
    }
}

pub struct GridOffsetIter<'grid, T> {
    grid: &'grid Grid<T>,
    next: Offset2D,
}

impl<T> Iterator for GridOffsetIter<'_, T> {
    type Item = Offset2D;

    fn next(&mut self) -> Option<Self::Item> {
        if self.next[1] >= self.grid.height {
            return None;
        }

        let to_return = self.next;

        self.next[0] += 1;

        if self.next[0] >= self.grid.width {
            self.next[0] = 0;
            self.next[1] += 1;
        }

        Some(to_return)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path {
    pub cost: usize,
    pub offset: Offset2D,
    pub path_history: Vec<Offset2D>,
}

impl Ord for Path {
    fn cmp(&self, other: &Self) -> Ordering {
        self.cost.cmp(&other.cost)
    }
}

impl PartialOrd for Path {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub trait Traversability {
    fn is_traversable(&self) -> bool;
}

impl<T> Grid<T>
where
    T: Traversability,
{
    pub fn find_optimal_path(&self, from: Offset2D, to: Offset2D) -> Option<Path> {
        let initial = Path {
            cost: 0,
            offset: from,
            path_history: Vec::new(),
        };

        let mut visited = HashSet::<Offset2D>::new();
        visited.insert(initial.offset);

        let mut nexts = BinaryHeap::<Reverse<Path>>::new();
        nexts.push(Reverse(initial));

        while let Some(Reverse(path)) = nexts.pop() {
            for next_offset in Direction::iter()
                .map(Direction::into_offset)
                .map(|offset| path.offset + offset)
            {
                let Some(tile) = self.get_tile_at(next_offset) else {
                    continue;
                };

                if !tile.is_traversable() {
                    continue;
                }

                // By necessity of the minheap, if we've visited this place then
                // we've already visited it in a more optimal way
                if visited.contains(&next_offset) {
                    continue;
                }

                visited.insert(next_offset);

                let next_cost = path.cost + 1;

                let mut path_history = path.path_history.clone();
                path_history.push(next_offset);

                let next_path = Path {
                    cost: next_cost,
                    offset: next_offset,
                    path_history,
                };

                // Are we there yet?
                if next_offset == to {
                    return Some(next_path);
                }

                nexts.push(Reverse(next_path));
            }
        }

        None
    }

    pub fn calculate_all_costs_from(&self, from: Offset2D) -> HashMap<Offset2D, usize> {
        let mut costs = HashMap::new();

        let initial = Path {
            cost: 0,
            offset: from,
            path_history: Vec::new(),
        };

        costs.insert(from, 0);

        let mut visited = HashSet::<Offset2D>::new();
        visited.insert(initial.offset);

        let mut nexts = BinaryHeap::<Reverse<Path>>::new();
        nexts.push(Reverse(initial));

        while let Some(Reverse(path)) = nexts.pop() {
            for next_offset in Direction::iter()
                .map(Direction::into_offset)
                .map(|offset| path.offset + offset)
            {
                let Some(tile) = self.get_tile_at(next_offset) else {
                    continue;
                };

                if !tile.is_traversable() {
                    continue;
                }

                // By necessity of the minheap, if we've visited this place then
                // we've already visited it in a more optimal way
                if visited.contains(&next_offset) {
                    continue;
                }

                visited.insert(next_offset);

                let next_cost = path.cost + 1;

                let mut path_history = path.path_history.clone();
                path_history.push(next_offset);

                let next_path = Path {
                    cost: next_cost,
                    offset: next_offset,
                    path_history,
                };

                costs.insert(next_offset, next_cost);

                nexts.push(Reverse(next_path));
            }
        }

        costs
    }
}

impl<T> Grid<T> {
    /// ```
    /// # use advent_of_code_2026_lib::{Grid, Offset};
    ///
    /// let mut grid = Grid::<char>::from("123\n456\n789\n");
    /// grid.transpose();
    ///
    /// let transposed = grid
    ///     .iter_offsets()
    ///     .map(|offset| grid.get_tile_at_unchecked(offset))
    ///     .collect::<String>();
    ///
    /// assert_eq!(transposed, "147258369");
    /// ```
    pub fn transpose(&mut self) {
        if self.width == 0 && self.height == 0 {
            return;
        }

        if self.width != self.height {
            todo!();
        }

        for w in 0..self.width {
            for h in (w + 1)..self.height {
                let from = self.to_index_unchecked(Offset::<isize, 2>([w, h]));
                let to = self.to_index_unchecked(Offset::<isize, 2>([h, w]));

                // SAFETY: from and to are never the same index.
                let [from, to] = unsafe { self.tiles.get_disjoint_unchecked_mut([from, to]) };

                std::mem::swap(from, to);
            }
        }
    }

    /// ```
    /// # use advent_of_code_2026_lib::{Grid, Offset};
    ///
    /// let mut grid = Grid::<char>::from("123\n456\n789\n");
    /// grid.flip_vertical();
    ///
    /// let transposed = grid
    ///     .iter_offsets()
    ///     .map(|offset| grid.get_tile_at_unchecked(offset))
    ///     .collect::<String>();
    ///
    /// assert_eq!(transposed, "789456123");
    /// ```
    pub fn flip_vertical(&mut self) {
        let width = self.width;
        let height = self.height;

        if width == 0 && height == 0 {
            return;
        }

        let width_unsigned = self.width.cast_unsigned();

        for h in 0..height / 2 {
            let from_idx = self.to_index_unchecked(Offset::<isize, 2>([0, h]));
            let to_idx = self.to_index_unchecked(Offset::<isize, 2>([0, height - h - 1]));

            let (from, to) = self.tiles.split_at_mut(to_idx);
            let from = &mut from[from_idx..width_unsigned];
            let to = &mut to[0..width_unsigned];

            from.swap_with_slice(to);
        }
    }

    /// ```
    /// # use advent_of_code_2026_lib::{Grid, Offset};
    ///
    /// let mut grid = Grid::<char>::from("123\n456\n789\n");
    /// grid.flip_horizontal();
    ///
    /// let transposed = grid
    ///     .iter_offsets()
    ///     .map(|offset| grid.get_tile_at_unchecked(offset))
    ///     .collect::<String>();
    ///
    /// assert_eq!(transposed, "321654987");
    /// ```
    pub fn flip_horizontal(&mut self) {
        let width = self.width;
        let height = self.height;

        if width == 0 && height == 0 {
            return;
        }

        for h in 0..height {
            let from_idx = self.to_index_unchecked(Offset::<isize, 2>([0, h]));
            let to_idx = self.to_index_unchecked(Offset::<isize, 2>([self.width - 1, h]));

            let tiles = self.tiles.as_mut_slice();
            tiles[from_idx..=to_idx].reverse();
        }
    }

    /// ```
    /// # use advent_of_code_2026_lib::{Grid, Offset};
    ///
    /// let mut grid = Grid::<char>::from("123\n456\n789\n");
    /// grid.rotate_counter_clockwise();
    ///
    /// let transposed = grid
    ///     .iter_offsets()
    ///     .map(|offset| grid.get_tile_at_unchecked(offset))
    ///     .collect::<String>();
    ///
    /// assert_eq!(transposed, "369258147");
    /// ```
    pub fn rotate_counter_clockwise(&mut self) {
        self.transpose();
        self.flip_vertical();
    }

    /// ```
    /// # use advent_of_code_2026_lib::{Grid, Offset};
    ///
    /// let mut grid = Grid::<char>::from("123\n456\n789\n");
    /// grid.rotate_clockwise();
    ///
    /// let transposed = grid
    ///     .iter_offsets()
    ///     .map(|offset| grid.get_tile_at_unchecked(offset))
    ///     .collect::<String>();
    ///
    /// assert_eq!(transposed, "741852963");
    /// ```
    pub fn rotate_clockwise(&mut self) {
        self.transpose();
        self.flip_horizontal();
    }

    /// ```
    /// # use advent_of_code_2026_lib::{Grid, Offset};
    ///
    /// let from = Grid::<char>::from("45\n67\n");
    /// let target = &mut Grid::<char>::from("1111\n2222\n3333\n4444\n");
    ///
    /// from.blit_to_target(target, Offset::<isize, 2>([1, 1]));
    ///
    /// let result = target
    ///     .iter_offsets()
    ///     .map(|offset| target.get_tile_at_unchecked(offset))
    ///     .collect::<String>();
    ///
    /// assert_eq!(result, "1111245236734444");
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if self does not fit into target at the specified offset.
    pub fn blit_to_target(&self, target: &mut Grid<T>, offset_in_target: Offset2D)
    where
        T: Copy,
    {
        assert!(target.is_on_grid(offset_in_target));
        assert!(
            target.is_on_grid(offset_in_target + Offset::<isize, 2>([self.width, self.height]))
        );

        for h in 0..self.height {
            let from = (h * self.width).cast_unsigned();
            let to = from + self.width.cast_unsigned();

            let target_from =
                target.to_index_unchecked(offset_in_target + Offset::<isize, 2>([0, h]));
            let target_to = target_from + self.width.cast_unsigned();

            target.tiles[target_from..target_to].copy_from_slice(&self.tiles[from..to]);
        }
    }

    /// ```
    /// # use advent_of_code_2026_lib::{Grid, Offset};
    ///
    /// #[derive(Copy, Clone)]
    /// enum Number {
    ///     Four,
    ///     Five,
    ///     Six,
    ///     Seven
    /// }
    ///
    /// let from = {
    ///     let mut grid = Grid::<Number>::new_with_dimensions(2, 2, Number::Four);
    ///     *grid.get_tile_at_mut_unchecked(Offset::<isize, 2>([0, 0])) = Number::Four;
    ///     *grid.get_tile_at_mut_unchecked(Offset::<isize, 2>([1, 0])) = Number::Five;
    ///     *grid.get_tile_at_mut_unchecked(Offset::<isize, 2>([0, 1])) = Number::Six;
    ///     *grid.get_tile_at_mut_unchecked(Offset::<isize, 2>([1, 1])) = Number::Seven;
    ///     grid
    /// };
    /// let target = &mut Grid::<char>::from("1111\n2222\n3333\n4444\n");
    ///
    /// impl From<&Number> for char {
    ///     fn from(value: &Number) -> Self {
    ///         match value {
    ///             Number::Four => '4',
    ///             Number::Five => '5',
    ///             Number::Six => '6',
    ///             Number::Seven => '7',
    ///         }
    ///     }
    /// }
    ///
    /// from.blit_to_target_into(target, Offset::<isize, 2>([1, 1]));
    ///
    /// let result = target
    ///     .iter_offsets()
    ///     .map(|offset| target.get_tile_at_unchecked(offset))
    ///     .collect::<String>();
    ///
    /// assert_eq!(result, "1111245236734444");
    /// ```
    ///
    /// # Panics
    ///
    /// Panics if self does not fit into target at the specified offset.
    pub fn blit_to_target_into<U>(&self, target: &mut Grid<U>, offset_in_target: Offset2D)
    where
        U: for<'a> From<&'a T>,
    {
        assert!(target.is_on_grid(offset_in_target));
        assert!(
            target.is_on_grid(offset_in_target + Offset::<isize, 2>([self.width, self.height]))
        );

        for self_offset in self.iter_offsets() {
            let from = self.get_tile_at_unchecked(self_offset);
            let target_to = target.get_tile_at_mut_unchecked(offset_in_target + self_offset);

            *target_to = from.into();
        }
    }
}
