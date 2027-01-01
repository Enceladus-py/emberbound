//! Apple's Game Center (#143), for players who link the game to it. Nothing
//! here runs before they do. `src/game_account.rs` decides what is asked when.
//!
//! There is no binding for GameKit that goes with winit's version of the
//! others, so its classes are asked for by name.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use block2::RcBlock;
use emberbound_domain::ports::SignIn;
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject, NSObject};
use objc2::{ClassType, DeclaredClass, declare_class, msg_send, msg_send_id, mutability};
use objc2_foundation::{MainThreadMarker, NSArray, NSError, NSString};
use objc2_ui_kit::UIViewController;

use crate::ios::{game_screen, on_main};

#[link(name = "GameKit", kind = "framework")]
unsafe extern "C" {}

/// [`SignIn`], as the main thread last saw it.
static STANDING: AtomicU8 = AtomicU8::new(OUT);
const OUT: u8 = 0;
const ASKING: u8 = 1;
const IN: u8 = 2;

/// The player just asked: Game Center may show its own sign-in screen, once.
static MAY_SHOW: AtomicBool = AtomicBool::new(false);

pub fn signed_in() -> SignIn {
    match STANDING.load(Ordering::Relaxed) {
        IN => SignIn::In,
        ASKING => SignIn::Asking,
        _ => SignIn::Out,
    }
}

/// Signs the player in, with Game Center's own screen if they just asked for it
/// and it needs one.
pub fn sign_in(asked: bool) {
    STANDING.store(ASKING, Ordering::Relaxed);
    MAY_SHOW.store(asked, Ordering::Relaxed);
    on_main(|_| {
        let Some(player) = local_player() else {
            STANDING.store(OUT, Ordering::Relaxed);
            return;
        };
        // Called now, after the screen it gives, and whenever the player signs in
        // or out in the phone's settings. Always on the main thread.
        let answered = RcBlock::new(|screen: *mut UIViewController, _error: *mut NSError| {
            // Once answered, a screen that comes later was not asked for.
            let may_show = MAY_SHOW.swap(false, Ordering::Relaxed);
            // SAFETY: a screen GameKit holds during the call, or none.
            if let Some(screen) = unsafe { Retained::retain(screen) } {
                let shown = may_show && present(&screen);
                STANDING.store(if shown { ASKING } else { OUT }, Ordering::Relaxed);
                return;
            }
            // SAFETY: a property of `GKLocalPlayer`, a yes or no.
            let signed_in =
                local_player().is_some_and(|player| unsafe { msg_send![&player, isAuthenticated] });
            STANDING.store(if signed_in { IN } else { OUT }, Ordering::Relaxed);
        });
        // SAFETY: as `GKLocalPlayer` declares it; it copies the block.
        let _: () = unsafe { msg_send![&player, setAuthenticateHandler: &*answered] };
    });
}

/// The player took the link back: a screen still on its way is not shown.
pub fn forget() {
    MAY_SHOW.store(false, Ordering::Relaxed);
}

/// Tells how far achievements are, each by its ID and in percent. What Game
/// Center knows already, or does not know at all, it leaves be.
pub fn report(marks: Vec<(String, f64)>) {
    on_main(move |_| {
        let Some(class) = AnyClass::get("GKAchievement") else { return };
        let marks: Vec<Retained<AnyObject>> = marks
            .iter()
            // SAFETY: as `GKAchievement` declares these.
            .filter_map(|(id, percent)| unsafe {
                let mark: Allocated<AnyObject> = msg_send_id![class, alloc];
                let mark: Option<Retained<AnyObject>> =
                    msg_send_id![mark, initWithIdentifier: &*NSString::from_str(id)];
                let mark = mark?;
                let _: () = msg_send![&mark, setPercentComplete: *percent];
                // The game shows its own notice.
                let _: () = msg_send![&mark, setShowsCompletionBanner: false];
                Some(mark)
            })
            .collect();
        let marks = NSArray::from_vec(marks);
        let told = RcBlock::new(|error: *mut NSError| {
            // SAFETY: an error that lives for the call, or none.
            if let Some(error) = unsafe { error.as_ref() } {
                bevy::log::warn!("Game Center did not take the achievements: {error}");
            }
        });
        // SAFETY: an array of `GKAchievement`s, and a block the class copies.
        let _: () = unsafe { msg_send![class, reportAchievements: &*marks, withCompletionHandler: &*told] };
    });
}

/// `GKGameCenterViewControllerStateAchievements`.
const ACHIEVEMENTS: isize = 1;

/// Opens Game Center's list of the game's achievements.
pub fn show() {
    on_main(|main| {
        let Some(class) = AnyClass::get("GKGameCenterViewController") else { return };
        // SAFETY: on the main thread, as the class declares these. It does not
        // keep its delegate alive: `CLOSER` does.
        unsafe {
            let screen: Allocated<UIViewController> = msg_send_id![class, alloc];
            let screen: Option<Retained<UIViewController>> =
                msg_send_id![screen, initWithState: ACHIEVEMENTS];
            let Some(screen) = screen else { return };
            CLOSER.with_borrow_mut(|closer| {
                let closer = closer.get_or_insert_with(|| Closer::new(main));
                let _: () = msg_send![&screen, setGameCenterDelegate: &**closer];
            });
            present(&screen);
        }
    });
}

thread_local! {
    /// Only the main thread's is ever used.
    static CLOSER: RefCell<Option<Retained<Closer>>> = const { RefCell::new(None) };
}

declare_class!(
    /// Takes Game Center's list away when the player is done with it, which it
    /// leaves to the game.
    struct Closer;

    // SAFETY: `NSObject` asks nothing of its subclasses, and it is made and
    // called on the main thread only.
    unsafe impl ClassType for Closer {
        type Super = NSObject;
        type Mutability = mutability::MainThreadOnly;
        const NAME: &'static str = "AlazarGameCenterCloser";
    }

    impl DeclaredClass for Closer {}

    unsafe impl Closer {
        #[method(gameCenterViewControllerDidFinish:)]
        fn done(&self, screen: &UIViewController) {
            // SAFETY: on the main thread, with nothing to call back.
            unsafe { screen.dismissViewControllerAnimated_completion(true, None) };
        }
    }
);

impl Closer {
    fn new(main: MainThreadMarker) -> Retained<Self> {
        let this = main.alloc::<Self>().set_ivars(());
        // SAFETY: `NSObject`'s own `init`.
        unsafe { msg_send_id![super(this), init] }
    }
}

fn local_player() -> Option<Retained<AnyObject>> {
    let class = AnyClass::get("GKLocalPlayer")?;
    // SAFETY: a class property, always there.
    unsafe { msg_send_id![class, localPlayer] }
}

/// Shows `screen` over the game, unless something else is. On the main thread.
fn present(screen: &UIViewController) -> bool {
    let Some(game) = MainThreadMarker::new().and_then(game_screen) else { return false };
    // SAFETY: on the main thread, with nothing to call back.
    unsafe {
        if game.presentedViewController().is_some() {
            return false;
        }
        game.presentViewController_animated_completion(screen, true, None);
    }
    true
}
