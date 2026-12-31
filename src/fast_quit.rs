use super::{Game, integrated::Integrated};
use horizon_client::Result;
use std::cell::RefCell;

// The integrated server already runs on its own thread. Keep its owner, error
// channel and emergency save alive until the normal join succeeds.
thread_local! {static SAVING:RefCell<Option<Integrated>>=const{RefCell::new(None)};}

pub fn active() -> bool {
    SAVING.with_borrow(Option::is_some)
}
pub fn wait() -> Result<()> {
    if let Some(server) = SAVING.take() {
        sodium_options::worlds::saving(false);
        server.stop()?;
    }
    Ok(())
}
pub fn poll(game: &mut Game<'_>) {
    if !SAVING.with_borrow(|s| s.as_ref().is_some_and(Integrated::stopped)) {
        return;
    }
    let result = wait();
    if let Some(t) = game.title.as_mut() {
        match result {
            Ok(()) => t.worlds_changed(),
            Err(e) => t.failed(format!("The previous world could not be saved: {e}")),
        }
    } else if let Err(e) = result {
        eprintln!("World save failed: {e}");
    }
}
pub fn leave(game: &mut Game<'_>) -> Result<bool> {
    let Some(server) = game.integrated.take() else {
        return Ok(false);
    };
    SAVING.replace(Some(server));
    eprintln!("Sodium Options: waiting for the integrated save from the title menu");
    sodium_options::worlds::saving(true);
    let save = game.pending_save.take();
    if let Err(e) = game.leave_server(None) {
        game.pending_save = save;
        game.integrated = SAVING.take();
        sodium_options::worlds::saving(false);
        return Err(e);
    }
    game.clock.reset();
    game.previous = std::time::Instant::now();
    Ok(false)
}
