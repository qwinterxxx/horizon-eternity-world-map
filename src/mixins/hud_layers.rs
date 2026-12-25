fn on_hud_layers(done: (), game: &mut Game<'_>, batch: &mut HudBatch) {
    crate::game::eternity_world_map_bridge::on_hud_layers(game, batch);
    done
}
