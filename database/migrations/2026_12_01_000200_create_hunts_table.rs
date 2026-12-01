use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("hunts", |table| {
            table.id();
            table.string("name");
            table.text("description").nullable();
            table.string("status").default("draft").index();
            table.string("difficulty").default("easy");
            table.string("hunt_type").default("for_fun");
            table.string("language").default("en");
            table.string("theme").nullable();
            table.integer("estimated_duration_min").nullable();
            table.integer("total_distance_meters").nullable();
            table.double("center_lat").nullable();
            table.double("center_lng").nullable();
            table.text("completion_message").nullable();
            table.text("treasure_location").nullable();
            table.string("treasure_access_code").nullable();
            table.text("treasure_hint").nullable();
            table.string("treasure_image_path").nullable();
            table.timestamp("treasure_claimed_at").nullable();
            table.string("treasure_claimed_by").nullable();
            table.jsonb("tags").default("[]");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("clues", |table| {
            table.id();
            table.foreign_id("hunt_id").constrained().cascade_on_delete();
            table.foreign_id("location_id").constrained().cascade_on_delete();
            table.integer("sequence_number").nullable();
            table.string("title").nullable();
            table.text("description").nullable();
            table.text("riddle").nullable();
            table.string("difficulty").default("easy");
            table.jsonb("hints").default("[]");
            table.text("fun_fact").nullable();
            table.text("story_bridge").nullable();
            table.string("bonus_task").nullable();
            table.string("image_url").nullable();
            table.text("reasoning").nullable();
            table.boolean("proximity_feedback").default(true);
            table.timestamps();

            table.index("location_id");
            table.unique(["hunt_id", "location_id"]);
            table.unique(["hunt_id", "sequence_number"]);
        })
        .await
}
