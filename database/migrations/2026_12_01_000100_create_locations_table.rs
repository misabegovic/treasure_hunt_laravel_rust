use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("locations", |table| {
            table.id();
            table.string("name");
            table.string("city").index();
            table.string("country").index();
            table.double("lat");
            table.double("long");
            table.text("description").nullable();
            table.text("reasoning").nullable();
            table.string("difficulty").default("easy");
            table.integer("unlock_radius").nullable();
            table.double("avg_player_lat").nullable();
            table.double("avg_player_lng").nullable();
            table.double("confidence_score").default(0.5);
            table.integer("usage_count").default(0);
            table.string("verification_state").default("ai_generated");
            table.jsonb("tags").default("[]");
            table.timestamps();

            table.index(["lat", "long"]);
        })
        .await
}
