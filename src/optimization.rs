use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct OptimizedRoute {
    pub waypoints: Vec<(f64, f64)>,
    pub distance: f64,
}

fn distance(p1: (f64, f64), p2: (f64, f64)) -> f64 {
    ((p2.0 - p1.0).powi(2) + (p2.1 - p1.1).powi(2)).sqrt()
}

fn calculate_distance(waypoints: &[(f64, f64)]) -> f64 {
    waypoints.windows(2).map(|w| distance(w[0], w[1])).sum()
}

fn fitness(route: &OptimizedRoute) -> f64 {
    if route.distance == 0.0 {
        f64::MAX
    } else {
        1.0 / route.distance
    }
}

pub fn genetic_algorithm(
    population_size: usize,
    generations: usize,
    mutation_rate: f64,
    waypoints: Vec<(f64, f64)>,
) -> OptimizedRoute {
    if waypoints.len() < 3 {
        let dist = calculate_distance(&waypoints);
        return OptimizedRoute { waypoints, distance: dist };
    }

    let mut rng = rand::thread_rng();
    let mut population: Vec<OptimizedRoute> = (0..population_size)
        .map(|_| {
            let mut wp = waypoints.clone();
            wp.shuffle(&mut rng);
            let dist = calculate_distance(&wp);
            OptimizedRoute { waypoints: wp, distance: dist }
        })
        .collect();

    for _ in 0..generations {
        population.sort_by(|a, b| fitness(b).partial_cmp(&fitness(a)).unwrap());
        let selected = population[..population_size / 2].to_vec();
        let mut new_population = selected.clone();

        while new_population.len() < population_size {
            let parent1 = &selected[rng.gen_range(0..selected.len())];
            let parent2 = &selected[rng.gen_range(0..selected.len())];
            let crossover_point = rng.gen_range(1..waypoints.len() - 1);

            let mut child_waypoints = parent1.waypoints[..crossover_point].to_vec();
            for wp in &parent2.waypoints {
                if !child_waypoints.contains(wp) {
                    child_waypoints.push(*wp);
                }
            }

            let dist = calculate_distance(&child_waypoints);
            new_population.push(OptimizedRoute {
                waypoints: child_waypoints,
                distance: dist,
            });
        }

        for route in new_population.iter_mut() {
            if rng.gen::<f64>() < mutation_rate {
                let i = rng.gen_range(0..waypoints.len());
                let j = rng.gen_range(0..waypoints.len());
                route.waypoints.swap(i, j);
                route.distance = calculate_distance(&route.waypoints);
            }
        }
        population = new_population;
    }

    population.sort_by(|a, b| fitness(b).partial_cmp(&fitness(a)).unwrap());
    population[0].clone()
}
