use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("teams", |table| {
            table.id();
            table.string("name").length(50);
            table.string("invite_code").unique();
            table.timestamps();
        })
        .await?;

    tx.query("CREATE UNIQUE INDEX teams_lower_name_unique ON teams (lower(name))")
        .statement()
        .await?;

    tx.schema()
        .create("team_memberships", |table| {
            table.id();
            table.foreign_id("team_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();

            table.index("team_id");
            table.unique(["user_id"]);
            table.timestamps();
        })
        .await
}
