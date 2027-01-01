//! Stick-figure exercise demos as plain numbers, so they can be checked without a window.
//!
//! The canvas is 100 x 100 with y pointing down and the floor at y = 90.
//! Joint order: head, shoulder, hip, near knee, near foot, far knee, far foot,
//! near elbow, near hand, far elbow, far hand.

pub type Pose = [(f32, f32); 11];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Move {
    March, Walk, Carry, Squat, PushUp, Row, Bridge, Plank, SidePlank, DeadBug,
    Lunge, Press, Hinge, PullDown, BirdDog, HipStretch, ChestStretch, Rest,
}

impl Move {
    pub const ALL: [Move; 18] = [
        Move::March, Move::Walk, Move::Carry, Move::Squat, Move::PushUp, Move::Row,
        Move::Bridge, Move::Plank, Move::SidePlank, Move::DeadBug, Move::Lunge, Move::Press,
        Move::Hinge, Move::PullDown, Move::BirdDog, Move::HipStretch, Move::ChestStretch,
        Move::Rest,
    ];

    /// Picks the demo for an exercise name from the weekly plan.
    pub fn for_exercise(name: &str) -> Move {
        // Order matters: "Warm-up ... walk" and "Side plank" must win over shorter words.
        const KEYS: [(&str, Move); 22] = [
            ("Warm-up", Move::March), ("Squat (", Move::Squat), ("Split squat", Move::Lunge),
            ("Push-up", Move::PushUp), ("row", Move::Row), ("Glute bridge", Move::Bridge),
            ("Hip thrust", Move::Bridge), ("Side plank", Move::SidePlank), ("Plank", Move::Plank),
            ("Dead bug", Move::DeadBug), ("lunge", Move::Lunge), ("Overhead press", Move::Press),
            ("Romanian", Move::Hinge), ("pull-down", Move::PullDown), ("Bird dog", Move::BirdDog),
            ("Hip flexor", Move::HipStretch), ("Chest", Move::ChestStretch),
            ("Farmer", Move::Carry), ("walk or cycling", Move::Walk), ("Easy walk", Move::Walk),
            ("Football", Move::March), ("Rest", Move::Rest),
        ];
        KEYS.iter().find(|(k, _)| name.contains(k)).map_or(Move::March, |&(_, m)| m)
    }

    pub fn tip(self) -> &'static str {
        match self {
            Move::March => "Lift your knees and swing your arms at an easy pace.",
            Move::Walk => "Walk tall. You should still be able to talk.",
            Move::Carry => "Hold the weights by your sides, shoulders back, small steps.",
            Move::Squat => "Sit hips back and down, chest up, feet flat.",
            Move::PushUp => "Keep one straight line from head to heels.",
            Move::Row => "Flat back. Pull the elbow towards your hip.",
            Move::Bridge => "Drive through your heels and squeeze at the top.",
            Move::Plank => "Brace your stomach and keep breathing.",
            Move::SidePlank => "Hips up, body in one line. Do both sides.",
            Move::DeadBug => "Lower back stays down while opposite arm and leg reach.",
            Move::Lunge => "Drop the back knee gently; front foot stays flat.",
            Move::Press => "Press straight up without arching your back.",
            Move::Hinge => "Push hips back, slight knee bend, back flat.",
            Move::PullDown => "Pull elbows down to your ribs.",
            Move::BirdDog => "Reach opposite arm and leg without twisting.",
            Move::HipStretch => "Ease the hips forward. No bouncing.",
            Move::ChestStretch => "Open the arms gently and breathe.",
            Move::Rest => "Relax. Recovery is when you grow.",
        }
    }

    /// Seconds for one full repetition.
    pub fn period(self) -> f32 {
        match self {
            Move::March | Move::Walk | Move::Carry => 1.2,
            Move::Plank | Move::SidePlank | Move::HipStretch | Move::ChestStretch | Move::Rest => 4.0,
            _ => 2.8,
        }
    }

    pub fn holds_weights(self) -> bool {
        matches!(self, Move::Carry | Move::Row | Move::Press | Move::Hinge)
    }

    /// The two end positions of the movement.
    fn keys(self) -> (Pose, Pose) {
        const STAND: Pose = [(50.,19.),(50.,31.),(50.,55.),(51.,72.),(52.,90.),(49.,72.),(48.,90.),(52.,43.),(53.,55.),(48.,43.),(47.,55.)];
        match self {
            Move::March => (
                [(50.,19.),(50.,31.),(50.,55.),(66.,58.),(62.,75.),(49.,72.),(48.,90.),(42.,42.),(40.,54.),(60.,41.),(68.,33.)],
                [(50.,19.),(50.,31.),(50.,55.),(51.,72.),(52.,90.),(65.,58.),(61.,75.),(60.,41.),(68.,33.),(42.,42.),(40.,54.)],
            ),
            Move::Walk => (
                [(50.,19.),(50.,31.),(50.,55.),(59.,71.),(66.,89.),(44.,72.),(34.,86.),(43.,42.),(40.,53.),(57.,42.),(63.,52.)],
                [(50.,19.),(50.,31.),(50.,55.),(44.,72.),(34.,86.),(59.,71.),(66.,89.),(57.,42.),(63.,52.),(43.,42.),(40.,53.)],
            ),
            Move::Carry => (
                [(50.,19.),(50.,31.),(50.,55.),(57.,72.),(63.,89.),(45.,72.),(38.,87.),(50.,44.),(50.,57.),(50.,44.),(50.,57.)],
                [(50.,19.),(50.,31.),(50.,55.),(45.,72.),(38.,87.),(57.,72.),(63.,89.),(50.,44.),(50.,57.),(50.,44.),(50.,57.)],
            ),
            Move::Squat => (
                STAND,
                [(56.,36.),(53.,47.),(39.,68.),(57.,72.),(52.,90.),(55.,72.),(48.,90.),(65.,50.),(78.,48.),(63.,52.),(76.,51.)],
            ),
            Move::PushUp => (
                [(78.,49.),(68.,58.),(45.,68.),(31.,77.),(16.,87.),(31.,77.),(16.,87.),(68.,73.),(68.,89.),(68.,73.),(68.,89.)],
                [(79.,70.),(69.,77.),(45.,81.),(31.,84.),(16.,87.),(31.,84.),(16.,87.),(58.,76.),(68.,89.),(58.,76.),(68.,89.)],
            ),
            Move::Row => (
                [(74.,37.),(64.,45.),(42.,56.),(48.,73.),(43.,90.),(46.,73.),(39.,90.),(64.,58.),(64.,71.),(70.,56.),(74.,68.)],
                [(74.,37.),(64.,45.),(42.,56.),(48.,73.),(43.,90.),(46.,73.),(39.,90.),(52.,40.),(57.,52.),(70.,56.),(74.,68.)],
            ),
            Move::Bridge => (
                [(18.,83.),(29.,86.),(53.,87.),(66.,71.),(72.,89.),(64.,71.),(69.,89.),(41.,88.),(53.,89.),(41.,88.),(53.,89.)],
                [(18.,83.),(29.,86.),(51.,73.),(69.,71.),(72.,89.),(67.,71.),(69.,89.),(41.,88.),(53.,89.),(41.,88.),(53.,89.)],
            ),
            Move::Plank => (
                [(78.,66.),(67.,72.),(44.,77.),(30.,82.),(16.,87.),(30.,82.),(16.,87.),(67.,88.),(80.,89.),(67.,88.),(80.,89.)],
                [(78.,65.),(67.,71.),(44.,75.),(30.,81.),(16.,87.),(30.,81.),(16.,87.),(67.,88.),(80.,89.),(67.,88.),(80.,89.)],
            ),
            Move::SidePlank => (
                [(76.,52.),(66.,60.),(45.,73.),(31.,81.),(17.,88.),(32.,80.),(19.,86.),(68.,75.),(70.,89.),(66.,47.),(66.,34.)],
                [(76.,50.),(66.,58.),(45.,70.),(31.,79.),(17.,88.),(32.,78.),(19.,86.),(68.,74.),(70.,89.),(66.,45.),(66.,32.)],
            ),
            Move::DeadBug => (
                [(18.,83.),(30.,86.),(54.,87.),(56.,70.),(73.,70.),(54.,70.),(71.,70.),(30.,73.),(30.,60.),(32.,73.),(32.,60.)],
                [(18.,83.),(30.,86.),(54.,87.),(71.,80.),(88.,82.),(54.,70.),(71.,70.),(30.,73.),(30.,60.),(19.,77.),(7.,74.)],
            ),
            Move::Lunge => (
                [(50.,19.),(50.,31.),(50.,55.),(59.,71.),(64.,89.),(43.,72.),(33.,88.),(49.,43.),(50.,55.),(49.,43.),(50.,55.)],
                [(50.,31.),(50.,43.),(49.,67.),(66.,72.),(66.,90.),(40.,83.),(23.,86.),(49.,55.),(50.,67.),(49.,55.),(50.,67.)],
            ),
            Move::Press => (
                [(50.,19.),(50.,31.),(50.,55.),(51.,72.),(52.,90.),(49.,72.),(48.,90.),(59.,40.),(58.,28.),(41.,40.),(42.,28.)],
                [(50.,19.),(50.,31.),(50.,55.),(51.,72.),(52.,90.),(49.,72.),(48.,90.),(59.,19.),(56.,6.),(41.,19.),(44.,6.)],
            ),
            Move::Hinge => (
                STAND,
                [(73.,37.),(63.,45.),(40.,55.),(49.,72.),(51.,90.),(46.,72.),(47.,90.),(62.,58.),(61.,71.),(60.,58.),(59.,71.)],
            ),
            Move::PullDown => (
                [(50.,19.),(50.,31.),(50.,55.),(51.,72.),(52.,90.),(49.,72.),(48.,90.),(58.,21.),(64.,10.),(42.,21.),(36.,10.)],
                [(50.,19.),(50.,31.),(50.,55.),(51.,72.),(52.,90.),(49.,72.),(48.,90.),(63.,41.),(64.,28.),(37.,41.),(36.,28.)],
            ),
            Move::BirdDog => (
                [(75.,55.),(65.,62.),(42.,64.),(42.,87.),(26.,88.),(44.,87.),(28.,88.),(65.,75.),(65.,89.),(67.,75.),(67.,89.)],
                [(75.,55.),(65.,62.),(42.,64.),(42.,87.),(26.,88.),(24.,64.),(7.,62.),(65.,75.),(65.,89.),(78.,59.),(91.,56.)],
            ),
            Move::HipStretch => (
                [(47.,34.),(47.,46.),(46.,70.),(64.,72.),(65.,90.),(36.,88.),(19.,88.),(52.,58.),(60.,68.),(52.,58.),(60.,68.)],
                [(53.,36.),(53.,48.),(52.,72.),(69.,73.),(65.,90.),(36.,88.),(19.,88.),(58.,60.),(66.,69.),(58.,60.),(66.,69.)],
            ),
            Move::ChestStretch => (
                [(50.,19.),(50.,31.),(50.,55.),(51.,72.),(52.,90.),(49.,72.),(48.,90.),(58.,39.),(52.,38.),(42.,39.),(48.,38.)],
                [(50.,18.),(50.,31.),(50.,55.),(51.,72.),(52.,90.),(49.,72.),(48.,90.),(63.,35.),(76.,30.),(37.,35.),(24.,30.)],
            ),
            Move::Rest => (
                STAND,
                [(50.,18.),(50.,30.),(50.,55.),(51.,72.),(52.,90.),(49.,72.),(48.,90.),(54.,41.),(56.,53.),(46.,41.),(44.,53.)],
            ),
        }
    }

    /// Smoothly blends between the two positions as time passes.
    pub fn pose(self, seconds: f32) -> Pose {
        let (a, b) = self.keys();
        let t = 0.5 - 0.5 * (std::f32::consts::TAU * seconds / self.period()).cos();
        std::array::from_fn(|i| (a[i].0 + (b[i].0 - a[i].0) * t, a[i].1 + (b[i].1 - a[i].1) * t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figures_stay_on_the_canvas() {
        for m in Move::ALL {
            for i in 0..40 {
                for (x, y) in m.pose(i as f32 * 0.1) {
                    assert!((0.0..=100.0).contains(&x) && (0.0..=92.0).contains(&y), "{m:?}");
                }
            }
        }
    }

    #[test]
    fn every_planned_exercise_has_the_right_demo() {
        let cases = [
            ("Warm-up: brisk walk and arm circles", Move::March),
            ("Squat (bodyweight or goblet)", Move::Squat),
            ("Split squat", Move::Lunge),
            ("One-arm row (dumbbell or backpack)", Move::Row),
            ("Side plank", Move::SidePlank),
            ("Plank", Move::Plank),
            ("Brisk walk or cycling", Move::Walk),
            ("Rest, and plan your week", Move::Rest),
        ];
        for (name, expected) in cases {
            assert_eq!(Move::for_exercise(name), expected, "{name}");
        }
    }
}
