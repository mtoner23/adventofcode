use std::collections::{HashMap, VecDeque};
use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    let filepath = "src/input.txt";
    let file = fs::read_to_string(filepath)?;

    let lines = file.lines();

    // let mut lights;
    let mut lights: HashMap<i32, Vec<i32>> = HashMap::new();

    for l in lines {
        // println!("{}", l);
        let mut s = l.split("-");
        let l = s.next().unwrap().parse::<i32>().unwrap();
        if !lights.contains_key(&l) {
            lights.insert(l, Vec::new());
        }
        let r = s.next().unwrap().split(",");
        // let mut neighs: Vec<i32> = Vec::new();
        for n in r {
            let neigh = n.parse::<i32>().unwrap();
            lights.get_mut(&l).unwrap().push(neigh);
            if !lights.contains_key(&neigh) {
                lights.insert(neigh, Vec::new());
            }
            lights.get_mut(&neigh).unwrap().push(l);
        }
    }
    println!("{:?}", lights);
    // Part 1 peels `lights` apart, so keep an untouched copy for part 2
    let graph = lights.clone();

    while lights.len() > 1 {
        // Snapshot the whole outer ring first, so nodes in the next ring that
        // lose neighbours mid-round don't get peeled early.
        let edges: Vec<i32> = lights
            .iter()
            .filter(|(_, v)| v.len() < 4)
            .map(|(&k, _)| k)
            .collect();

        if edges.is_empty() {
            println!("No edge nodes found, ERROR: {:?}", lights);
            break;
        }

        for e in &edges {
            // remove() hands back the owned Vec, so no borrow of `lights` lingers
            if let Some(neighs) = lights.remove(e) {
                for n in neighs {
                    if let Some(v) = lights.get_mut(&n) {
                        v.retain(|&x| x != *e);
                    }
                }
            }
        }
        println!("Peeled {:?}, remaining: {:?}", edges, lights);
    }

    println!("Center: {:?}", lights.keys().next());

    // ---- Part 2: rebuild grid coordinates, then orient them ----
    // (id, target coords) for the anchor lights, and the light to locate
    let (anchors, query) = if filepath.ends_with("test.txt") {
        ([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7)
    } else {
        ([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)
    };

    // Corners are the only nodes with 2 neighbours. Pick one as the origin (A)
    // and a corner along the same side (B), exactly one side-length away.
    let mut corners: Vec<i32> = graph
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(&k, _)| k)
        .collect();
    corners.sort();
    let dist_a = bfs(&graph, corners[0]);
    let side = *dist_a.values().max().unwrap() / 2; // far corner is 2 sides away
    let b = *corners.iter().find(|&&c| dist_a[&c] == side).unwrap();
    let dist_b = bfs(&graph, b);

    // In a grid, distA = x + y and distB = (side - x) + y, so solve for x, y
    let pos = |id: i32| -> (i32, i32) {
        let (da, db) = (dist_a[&id], dist_b[&id]);
        ((da - db + side) / 2, (da + db - side) / 2)
    };

    // The 8 rotations/flips of a square grid
    let transforms: [fn(i32, i32) -> (i32, i32); 8] = [
        |x, y| (x, y),
        |x, y| (-y, x),
        |x, y| (-x, -y),
        |x, y| (y, -x),
        |x, y| (-x, y),
        |x, y| (x, -y),
        |x, y| (y, x),
        |x, y| (-y, -x),
    ];

    // Find the transform + translation that puts every anchor on its target
    for t in transforms {
        let (id0, target0) = anchors[0];
        let p0 = pos(id0);
        let r0 = t(p0.0, p0.1);
        let offset = (target0.0 - r0.0, target0.1 - r0.1);
        let place = |id: i32| {
            let p = pos(id);
            let r = t(p.0, p.1);
            (r.0 + offset.0, r.1 + offset.1)
        };
        if anchors.iter().all(|&(id, target)| place(id) == target) {
            let (x, y) = place(query);
            println!("Light {} goes at {},{}", query, x, y);
            break;
        }
    }

    return Ok(());
}

// Hop distance from `start` to every node
fn bfs(graph: &HashMap<i32, Vec<i32>>, start: i32) -> HashMap<i32, i32> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(u) = queue.pop_front() {
        for &v in &graph[&u] {
            if !dist.contains_key(&v) {
                dist.insert(v, dist[&u] + 1);
                queue.push_back(v);
            }
        }
    }
    dist
}
