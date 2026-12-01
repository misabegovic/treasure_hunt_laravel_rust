use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("adventures", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("hunt_id").constrained().cascade_on_delete();
            table.string("status").default("in_progress").index();
            table.foreign_id("current_clue_id").nullable().references("clues").null_on_delete();
            table.jsonb("solved_clue_ids").default("[]");
            table.jsonb("revealed_hints").default("[]");
            table.integer("hints_used").default(0);
            table.timestamp("last_hint_revealed_at").nullable();
            table.string("current_clue_claim_token").nullable();
            table.timestamp("current_clue_claim_token_expires_at").nullable();
            table.timestamp("last_check_at").nullable();
            table.double("last_check_lat").nullable();
            table.double("last_check_long").nullable();
            table.timestamps();

            table.index("user_id");
            table.index("hunt_id");
            table.index("current_clue_id");
        })
        .await?;

    // One in-progress adventure per user and hunt; completed and abandoned runs may repeat...
    tx.query(
        "CREATE UNIQUE INDEX adventures_user_hunt_in_progress_unique \
         ON adventures (user_id, hunt_id) WHERE status = 'in_progress'",
    )
    .statement()
    .await?;

    Ok(())
}
