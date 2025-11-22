use clap::{Command, arg};
use facet::Facet;
use rand::prelude::IndexedRandom;
use facet_pretty::FacetPretty;

#[derive(Facet)]
struct DayPlans {
    day_plans: Vec<Plan>,
}

#[derive(Facet, Debug)]
struct Plan {
    name: String,
    areas: Vec<Area>,
}

#[derive(Facet, Debug)]
struct Area {
    place: String,
    highlights: Vec<String>,
}

fn main() {
    let matches = Command::new("plan-choosi")
        .arg(arg!(<plans> "Path to a json list of plans"))
        .get_matches();

    let path: &String = matches.get_one("plans").expect("<plans> is required");
    let file = match std::fs::read(path) {
        Ok(f) => f,
        Err(e) => {
            println!("{e}");
            return;
        }
    };

    let plans: DayPlans = match facet_json::from_slice(&file) {
        Ok(p) => p,
        Err(e) => {
            println!("{e}");
            return;
        }
    };

    let plans = plans.day_plans;

    let mut rng = rand::rng();
    let plan = plans
        .choose(&mut rng)
        .expect("The json should not be empty");
    let plan_pretty = plan.pretty();

    println!("The selected plan is:");
    println!("{plan_pretty}");
}

