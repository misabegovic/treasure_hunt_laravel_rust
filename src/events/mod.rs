//! Broadcast events that keep open pages live: Inertia live props refresh when these arrive.

use laravel::event::Event;

/// Someone's standing changed: a clue was claimed, an adventure started or was abandoned,
/// or a player joined or left a team. Everyone may watch the leaderboard...
#[derive(Event)]
#[event(broadcast(public = "leaderboard"))]
pub struct LeaderboardChanged {
    pub hunt_id: Option<i64>,
}

/// An adventure moved on without its player acting, such as when a teammate claimed a clue.
#[derive(Event)]
#[event(broadcast(private = "adventures.{adventure_id}"))]
pub struct AdventureProgressed {
    pub adventure_id: i64,
}

/// A team's members or progress changed.
#[derive(Event)]
#[event(broadcast(private = "teams.{team_id}"))]
pub struct TeamChanged {
    pub team_id: i64,
}
