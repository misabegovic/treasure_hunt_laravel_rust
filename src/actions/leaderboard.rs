use std::collections::HashMap;

use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{Adventure, AdventureStatus, Hunt, Team, TeamMembership, User};

/// A team, or a solo player, on a leaderboard.
#[derive(Debug, Clone, Serialize)]
pub struct Entry {
    pub name: String,
    pub team: bool,
    pub member_count: usize,
    pub solved: usize,
    pub total: u64,
    pub completed: bool,
    pub last_solve_at: Timestamp,
}

/// Cumulative standing across every hunt, for the dashboard widget.
#[derive(Debug, Clone, Serialize)]
pub struct Overall {
    pub name: String,
    pub team: bool,
    pub total_solved: usize,
    pub completed_hunts: usize,
}

/// Per-hunt rankings: each team (or solo player) is ranked by its best adventure on the hunt,
/// most clues solved first, earliest progress breaking ties.
pub async fn hunt_rankings(hunts: &[Hunt]) -> laravel::Result<HashMap<i64, Vec<Entry>>> {
    let standings = Standings::load(hunts).await?;
    let mut rankings = HashMap::new();

    for hunt in hunts {
        let total = hunt.clues.count();
        let mut entries: HashMap<String, Entry> = HashMap::new();

        for adventure in standings.adventures.iter().filter(|a| a.hunt_id == hunt.id) {
            let (key, name, team) = standings.contender(adventure);
            let solved = adventure.solved_count();
            if entries.get(&key).is_some_and(|entry| solved <= entry.solved) {
                continue;
            }

            entries.insert(
                key,
                Entry {
                    member_count: team.map_or(1, |team| standings.member_count(team.id)),
                    team: team.is_some(),
                    name,
                    solved,
                    total,
                    completed: adventure.is_completed(),
                    last_solve_at: adventure.updated_at,
                },
            );
        }

        let mut entries: Vec<Entry> = entries.into_values().collect();
        entries.sort_by(|a, b| b.solved.cmp(&a.solved).then(a.last_solve_at.cmp(&b.last_solve_at)));
        rankings.insert(hunt.id, entries);
    }

    Ok(rankings)
}

/// The top contenders across all hunts: most hunts completed, then most clues solved.
pub async fn overall(hunts: &[Hunt], limit: usize) -> laravel::Result<Vec<Overall>> {
    let standings = Standings::load(hunts).await?;
    let mut totals: HashMap<String, Overall> = HashMap::new();

    for adventure in &standings.adventures {
        let (key, name, team) = standings.contender(adventure);
        let entry = totals.entry(key).or_insert_with(|| Overall {
            name,
            team: team.is_some(),
            total_solved: 0,
            completed_hunts: 0,
        });
        entry.total_solved += adventure.solved_count();
        entry.completed_hunts += usize::from(adventure.is_completed());
    }

    let mut entries: Vec<Overall> = totals.into_values().collect();
    entries.sort_by(|a, b| {
        b.completed_hunts
            .cmp(&a.completed_hunts)
            .then(b.total_solved.cmp(&a.total_solved))
    });
    entries.truncate(limit);

    Ok(entries)
}

/// Whether a leaderboard entry belongs to the given player (their team's entry, or their solo entry).
pub fn is_current(entry_name: &str, entry_team: bool, user: &User, team: Option<&Team>) -> bool {
    match team {
        Some(team) => entry_team && entry_name == team.name,
        None => !entry_team && entry_name == user.display_name(),
    }
}

struct Standings {
    adventures: Vec<Adventure>,
    teams_by_user: HashMap<i64, Team>,
    member_counts: HashMap<i64, usize>,
}

impl Standings {
    async fn load(hunts: &[Hunt]) -> laravel::Result<Self> {
        let adventures = Adventure::query()
            .filter(Adventure::hunt_id.is_in(hunts.iter().map(|hunt| hunt.id).collect::<Vec<_>>()))
            .filter(Adventure::status.is_in([AdventureStatus::InProgress, AdventureStatus::Completed]))
            .with(Adventure::user)
            .order_by(Adventure::id)
            .get()
            .await?;

        let memberships = TeamMembership::query().with(TeamMembership::team).get().await?;
        let mut member_counts = HashMap::new();
        for membership in &memberships {
            *member_counts.entry(membership.team_id).or_insert(0) += 1;
        }
        let teams_by_user = memberships
            .into_iter()
            .map(|membership| (membership.user_id, (*membership.team).clone()))
            .collect();

        Ok(Self {
            adventures,
            teams_by_user,
            member_counts,
        })
    }

    fn contender<'a>(&'a self, adventure: &Adventure) -> (String, String, Option<&'a Team>) {
        match self.teams_by_user.get(&adventure.user_id) {
            Some(team) => (format!("team_{}", team.id), team.name.clone(), Some(team)),
            None => (
                format!("user_{}", adventure.user_id),
                adventure.user.display_name(),
                None,
            ),
        }
    }

    fn member_count(&self, team_id: i64) -> usize {
        self.member_counts.get(&team_id).copied().unwrap_or(1)
    }
}
