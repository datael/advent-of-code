use advent_of_code_2026_lib::{Grid, Offset};
use std::{
    collections::{HashMap, HashSet},
    ops::{Deref, DerefMut},
    time::Instant,
};

const INPUT: &str = include_str!("../input.txt");

fn main() {
    let before = Instant::now();
    let part_1_result = solve_part1(INPUT);
    let after = Instant::now();
    println!("Part 1: {part_1_result}");
    println!("Part 1 took: {:?}", after - before);

    let before = Instant::now();
    let part_2_result = solve_part2::<Meta>(INPUT);
    let after = Instant::now();
    println!("Part 2: {part_2_result:?}");
    println!("Part 2 took: {:?}", after - before);
}

fn solve_part1(input: &str) -> usize {
    let mut light_grid = LightGrid::from(input);

    while light_grid.len() > 1 {
        let edge_lights = light_grid.find_edge_lights();
        light_grid.remove_lights(&edge_lights);
    }

    *light_grid.iter().next().unwrap().0
}

#[derive(Debug, Default)]
struct LightGrid(HashMap<usize, HashSet<usize>>);

impl Deref for LightGrid {
    type Target = HashMap<usize, HashSet<usize>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for LightGrid {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<&str> for LightGrid {
    fn from(value: &str) -> Self {
        let mut light_grid = LightGrid::default();
        let mut scratch = Vec::new();

        for line in value.lines() {
            let (light, connections) = line.split_once('-').unwrap();
            let light = light.parse().unwrap();
            let connections = connections
                .split(',')
                .map(str::parse::<usize>)
                .map(Result::unwrap);

            for connection in connections {
                scratch.push(connection);
            }

            let recorded_connections = light_grid.entry(light).or_default();
            for connected_light in scratch.iter() {
                recorded_connections.insert(*connected_light);
            }

            for connected_light in scratch.iter() {
                let recorded_connections = light_grid.entry(*connected_light).or_default();
                recorded_connections.insert(light);
            }

            scratch.clear();
        }

        light_grid
    }
}

impl LightGrid {
    fn find_edge_lights(&self) -> Vec<usize> {
        self.iter()
            .filter_map(|(&light, connections)| (connections.len() < 4).then_some(light))
            .collect()
    }

    fn remove_lights(&mut self, to_remove: &[usize]) {
        for connections in self.values_mut() {
            for connected_light in to_remove {
                connections.remove(connected_light);
            }
        }

        for light in to_remove {
            self.remove(light);
        }
    }
}

fn solve_part2<M: Part2Config>(input: &str) -> Offset<isize, 2> {
    let light_grid = LightGrid::from(input);

    let grid: Grid<usize> = light_grid.into();
    let (grid, offset) = orient_grid::<M>(grid);

    grid.find_first_offset_of(&M::NEEDLE)
        .map(|found| found + offset)
        .unwrap()
}

fn orient_grid<M: Part2Config>(mut grid: Grid<usize>) -> (Grid<usize>, Offset<isize, 2>) {
    for _ in 0..4 {
        if let Some(offset) = M::grid_matches(&grid) {
            return (grid, offset);
        }

        grid.rotate_clockwise();
    }

    grid.flip_horizontal();

    for _ in 0..4 {
        if let Some(offset) = M::grid_matches(&grid) {
            return (grid, offset);
        }

        grid.rotate_clockwise();
    }

    grid.flip_vertical();

    for _ in 0..4 {
        if let Some(offset) = M::grid_matches(&grid) {
            return (grid, offset);
        }

        grid.rotate_clockwise();
    }

    grid.flip_horizontal();

    for _ in 0..4 {
        if let Some(offset) = M::grid_matches(&grid) {
            return (grid, offset);
        }

        grid.rotate_clockwise();
    }

    panic!();
}

impl From<LightGrid> for Grid<usize> {
    fn from(value: LightGrid) -> Self {
        value.into_grid()
    }
}

impl LightGrid {
    #[allow(clippy::too_many_lines)] // Yeah yeah yeah I know
    fn into_grid(self) -> Grid<usize> {
        let arbitrary_corner = *self
            .iter()
            .filter(|(_, connections)| connections.len() == 2)
            .take(1)
            .next()
            .unwrap()
            .0;

        let mut grid = Grid::<usize> {
            width: 0,
            height: 0,
            tiles: vec![],
        };

        let mut placed = HashSet::with_capacity(self.capacity());
        let mut scratch_not_yet_connected = Vec::new();

        grid.tiles.push(arbitrary_corner);
        placed.insert(arbitrary_corner);
        grid.width += 1;

        let mut next_light = arbitrary_corner;

        macro_rules! refresh_not_yet_connected {
            () => {
                scratch_not_yet_connected.clear();

                for not_yet_connected in self
                    .get(&next_light)
                    .unwrap()
                    .iter()
                    .filter(|connected_light| !placed.contains(connected_light))
                    .copied()
                {
                    scratch_not_yet_connected.push(not_yet_connected);
                }
            };
        }

        // Top row
        'end_of_row: loop {
            refresh_not_yet_connected!();

            for connection in scratch_not_yet_connected.iter().copied() {
                let Some(connections) = self.get(&connection) else {
                    panic!();
                };

                if connections.len() == 4 {
                    // This is a light on the 2nd row; skip
                    continue;
                }

                next_light = connection;
                grid.tiles.push(connection);
                placed.insert(connection);
                grid.width += 1;

                if connections.len() == 3 {
                    // This was an edge
                    break;
                }

                // We found the other edge corner, so we now have the full top row
                break 'end_of_row;
            }
        }

        assert_eq!(self.len(), (grid.width * grid.width).cast_unsigned());
        grid.height = grid.width;

        // Now that we have the top row, we'll get the other 3-connection from the top left corner,
        // and then we'll continue to step right through the lights on the next row, searching for
        // the one connected to previous and the one in the row above.
        // Repeat until we reach the bottom corner.

        let mut y = 1;

        while y < grid.height - 1 {
            next_light = *grid.get_tile_at_unchecked(Offset([0, y - 1]));
            refresh_not_yet_connected!();

            for connection in scratch_not_yet_connected.iter().copied() {
                let Some(connections) = self.get(&connection) else {
                    panic!();
                };

                if connections.len() != 3 {
                    continue;
                }

                next_light = connection;
                grid.tiles.push(connection);
                placed.insert(connection);
                break;
            }

            let mut x = 0;

            'end_of_row: loop {
                refresh_not_yet_connected!();

                let light_above = *grid.get_tile_at_unchecked(Offset([x, y - 1]));

                for connection in scratch_not_yet_connected.iter().copied() {
                    let Some(connections) = self.get(&connection) else {
                        panic!();
                    };

                    if !connections.contains(&light_above) {
                        continue;
                    }

                    next_light = connection;
                    grid.tiles.push(connection);
                    placed.insert(connection);

                    if connections.len() == 3 {
                        break 'end_of_row;
                    }
                }

                x += 1;
            }

            y += 1;
        }

        next_light = *grid.get_tile_at_unchecked(Offset([0, y - 1]));
        refresh_not_yet_connected!();

        // Bottom left corner should be the only light not connected to the light above
        assert_eq!(scratch_not_yet_connected.len(), 1);

        let connection = scratch_not_yet_connected[0];

        next_light = connection;
        grid.tiles.push(connection);
        placed.insert(connection);

        let mut x = 0;

        // Bottom row is the simplest:
        // Each scratch_not_yet_connected will only ever have one entry.
        loop {
            refresh_not_yet_connected!();

            if scratch_not_yet_connected.is_empty() {
                assert_eq!(x, grid.height - 1);
                break;
            }

            assert_eq!(scratch_not_yet_connected.len(), 1);

            let connection = scratch_not_yet_connected[0];

            next_light = connection;
            grid.tiles.push(connection);
            placed.insert(connection);

            x += 1;
        }

        assert_eq!(self.len(), grid.tiles.len());

        grid
    }
}

trait Part2Config {
    const NEEDLE: usize;
    const OFFSET_OF_1: Offset<isize, 2>;
    const OFFSET_OF_2: Offset<isize, 2>;
    const OFFSET_OF_3: Offset<isize, 2>;

    fn grid_matches(grid: &Grid<usize>) -> Option<Offset<isize, 2>> {
        let offset_of_1 = grid.find_first_offset_of(&1)?;

        let doffset_of_2 = Self::OFFSET_OF_2 - Self::OFFSET_OF_1;
        let doffset_of_3 = Self::OFFSET_OF_3 - Self::OFFSET_OF_1;

        (grid.get_tile_at(offset_of_1 + doffset_of_2).copied() == Some(2)
            && grid.get_tile_at(offset_of_1 + doffset_of_3).copied() == Some(3))
        .then_some(Self::OFFSET_OF_1 - offset_of_1)
    }
}

struct Meta;

impl Part2Config for Meta {
    const NEEDLE: usize = 2026;
    const OFFSET_OF_1: Offset<isize, 2> = Offset([47, 30]);
    const OFFSET_OF_2: Offset<isize, 2> = Offset([29, 59]);
    const OFFSET_OF_3: Offset<isize, 2> = Offset([56, 35]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        for (input, expected) in [(
            r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#,
            6,
        )] {
            assert_eq!(solve_part1(input), expected);
        }
    }

    #[test]
    fn test_part2() {
        for (input, expected) in [(
            r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#,
            Offset([12, 22]),
        )] {
            struct TestConfig;

            impl Part2Config for TestConfig {
                const NEEDLE: usize = 7;
                const OFFSET_OF_1: Offset<isize, 2> = Offset([11, 20]);
                const OFFSET_OF_2: Offset<isize, 2> = Offset([10, 22]);
                const OFFSET_OF_3: Offset<isize, 2> = Offset([12, 20]);
            }
            assert_eq!(solve_part2::<TestConfig>(input), expected);
        }
    }
}
