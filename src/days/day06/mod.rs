use petgraph::algo::dijkstra;
use petgraph::graph::{NodeIndex, UnGraph};
use std::collections::HashMap;

fn parse_light_id(text: &str) -> usize {
    text.trim().parse().expect("not a light id: {text}")
}

fn parse_lights(input: &[&str]) -> UnGraph<usize, ()> {
    let mut graph: UnGraph<usize, ()> = UnGraph::new_undirected();
    let mut node_by_light_id: HashMap<usize, NodeIndex> = HashMap::new();

    for line in input {
        let (light, connections) = line.split_once('-').expect("line without a dash: {line}");

        let light_id = parse_light_id(light);
        let light_node = *node_by_light_id
            .entry(light_id)
            .or_insert_with(|| graph.add_node(light_id));

        for connected in connections.split(',') {
            let connected_id = parse_light_id(connected);
            let connected_node = *node_by_light_id
                .entry(connected_id)
                .or_insert_with(|| graph.add_node(connected_id));

            graph.update_edge(light_node, connected_node, ());
        }
    }

    graph
}

fn hops_to_farthest_light(graph: &UnGraph<usize, ()>, light: NodeIndex) -> usize {
    let hops_by_light = dijkstra(graph, light, None, |_| 1);

    let reaches_every_light = hops_by_light.len() == graph.node_count();
    if !reaches_every_light {
        return usize::MAX;
    }

    hops_by_light.values().copied().max().unwrap_or(0)
}

pub fn part1(input: Vec<&str>) -> usize {
    let graph = parse_lights(&input);

    let center = graph
        .node_indices()
        .min_by_key(|&light| (hops_to_farthest_light(&graph, light), graph[light]))
        .expect("no lights in the input");

    graph[center]
}

type Coordinates = (i64, i64);

const REF_ID: usize = 2026;

const KNOWN_LIGHTS: [(usize, Coordinates); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

fn node_of(graph: &UnGraph<usize, ()>, light_id: usize) -> NodeIndex {
    graph
        .node_indices()
        .find(|&node| graph[node] == light_id)
        .unwrap_or_else(|| panic!("light {light_id} is not in the graph"))
}

fn hops_from(graph: &UnGraph<usize, ()>, node: NodeIndex) -> HashMap<NodeIndex, i64> {
    dijkstra(graph, node, None, |_| 1).into_iter().collect()
}

fn find_corners(graph: &UnGraph<usize, ()>) -> Vec<NodeIndex> {
    let fewest_connections = graph
        .node_indices()
        .map(|node| graph.neighbors(node).count())
        .min()
        .expect("no lights in the input");

    graph
        .node_indices()
        .filter(|&node| graph.neighbors(node).count() == fewest_connections)
        .collect()
}

fn board_coordinates(hops_from_origin: i64, hops_from_x_corner: i64, side: i64) -> Coordinates {
    let x = (hops_from_origin - hops_from_x_corner + side) / 2;
    let y = hops_from_origin - x;
    (x, y)
}

fn locate_light(
    graph: &UnGraph<usize, ()>,
    known_lights: &[(usize, Coordinates)],
    target_id: usize,
) -> Coordinates {
    let side = graph.node_count().isqrt() as i64 - 1;
    let corners = find_corners(graph);
    let hops_by_corner: HashMap<NodeIndex, HashMap<NodeIndex, i64>> = corners
        .iter()
        .map(|&corner| (corner, hops_from(graph, corner)))
        .collect();

    for &origin in &corners {
        for &x_corner in &corners {
            let is_neighbouring_corner = hops_by_corner[&origin][&x_corner] == side;
            if !is_neighbouring_corner {
                continue;
            }

            let board_coordinates_of = |light_id: usize| {
                let node = node_of(graph, light_id);
                board_coordinates(
                    hops_by_corner[&origin][&node],
                    hops_by_corner[&x_corner][&node],
                    side,
                )
            };

            let offsets: Vec<Coordinates> = known_lights
                .iter()
                .map(|&(light_id, (puzzle_x, puzzle_y))| {
                    let (board_x, board_y) = board_coordinates_of(light_id);
                    (puzzle_x - board_x, puzzle_y - board_y)
                })
                .collect();

            let all_known_lights_agree = offsets.iter().all(|&offset| offset == offsets[0]);
            if all_known_lights_agree {
                let (offset_x, offset_y) = offsets[0];
                let (target_x, target_y) = board_coordinates_of(target_id);
                return (target_x + offset_x, target_y + offset_y);
            }
        }
    }

    panic!("no corner orientation matches the known lights");
}

pub fn part2(input: Vec<&str>) -> String {
    let graph = parse_lights(&input);

    let (x, y) = locate_light(&graph, &KNOWN_LIGHTS, REF_ID);

    format!("{x},{y}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const GRID_3X3: [&str; 7] = ["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"];

    #[test]
    fn parse_lights_test() {
        let graph = parse_lights(&GRID_3X3);

        let mut light_ids: Vec<usize> = graph.node_weights().copied().collect();
        light_ids.sort();
        assert_eq!(light_ids, vec![1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(graph.edge_count(), 12);

        let graph = parse_lights(&["1-2", "2-1"]);
        assert_eq!(graph.node_count(), 2);
        assert_eq!(graph.edge_count(), 1);
    }

    #[test]
    fn part1_test() {
        assert_eq!(part1(GRID_3X3.to_vec()), 6);
    }

    #[test]
    fn find_corners_test() {
        let graph = parse_lights(&GRID_3X3);

        let mut corner_ids: Vec<usize> = find_corners(&graph)
            .into_iter()
            .map(|node| graph[node])
            .collect();
        corner_ids.sort();

        assert_eq!(corner_ids, vec![2, 3, 4, 7]);
    }

    #[test]
    fn board_coordinates_test() {
        let graph = parse_lights(&GRID_3X3);
        let side = 2;

        let hops_from_origin = hops_from(&graph, node_of(&graph, 2));
        let hops_from_x_corner = hops_from(&graph, node_of(&graph, 4));

        let coordinates_of = |light_id: usize| {
            let node = node_of(&graph, light_id);
            board_coordinates(hops_from_origin[&node], hops_from_x_corner[&node], side)
        };

        assert_eq!(coordinates_of(2), (0, 0));
        assert_eq!(coordinates_of(9), (1, 0));
        assert_eq!(coordinates_of(4), (2, 0));
        assert_eq!(coordinates_of(5), (0, 1));
        assert_eq!(coordinates_of(6), (1, 1));
        assert_eq!(coordinates_of(1), (2, 1));
        assert_eq!(coordinates_of(7), (0, 2));
        assert_eq!(coordinates_of(8), (1, 2));
        assert_eq!(coordinates_of(3), (2, 2));
    }

    #[test]
    fn locate_light_test() {
        let graph = parse_lights(&GRID_3X3);

        let known_lights = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

        assert_eq!(locate_light(&graph, &known_lights, 7), (12, 22));
    }
}
