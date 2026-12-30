//! What the game asks of an iPhone or iPad: iOS's counterpart to `activity`.
//!
//! UIKit is only for the main thread, where the game's systems may not be:
//! each call here is left for that thread's next turn.

use objc2::rc::Retained;
use objc2_foundation::{CGPoint, CGRect, CGSize, MainThreadMarker, NSArray, NSDictionary, NSString, NSURL};
use objc2_ui_kit::{
    UIActivityViewController, UIApplication, UIImpactFeedbackGenerator, UIImpactFeedbackStyle,
    UIPopoverArrowDirection, UIViewController,
};

fn on_main(work: impl FnOnce(MainThreadMarker) + Send + 'static) {
    dispatch2::DispatchQueue::main().exec_async(move || {
        if let Some(main) = MainThreadMarker::new() {
            work(main);
        }
    });
}

/// A knock of the phone, `heavy` or light: iOS takes no length. An iPad has
/// nothing to knock with, and ignores it.
// Its successor needs iOS 17.5.
#[allow(deprecated)]
pub fn knock(heavy: bool) {
    let style = if heavy { UIImpactFeedbackStyle::Heavy } else { UIImpactFeedbackStyle::Medium };
    on_main(move |main| {
        // SAFETY: made and used on the main thread.
        unsafe {
            UIImpactFeedbackGenerator::initWithStyle(main.alloc(), style).impactOccurred();
        }
    });
}

/// Opens a web page, or a `mailto:` address, in the app that is for it.
pub fn open(address: &str) {
    let address = address.to_owned();
    on_main(move |main| {
        // SAFETY: a string that outlives the call.
        let Some(url) = (unsafe { NSURL::URLWithString(&NSString::from_str(&address)) }) else { return };
        let app = UIApplication::sharedApplication(main);
        // SAFETY: on the main thread, with no options and nothing to call back.
        unsafe { app.openURL_options_completionHandler(&url, &NSDictionary::new(), None) };
    });
}

/// Opens the share sheet with `text`.
pub fn share(text: &str) {
    let text = text.to_owned();
    on_main(move |main| {
        let Some(game) = game_screen(main) else { return };
        // SAFETY: on the main thread; an array of one string is what the sheet takes.
        unsafe {
            if game.presentedViewController().is_some() {
                return; // A second tap while the sheet comes up.
            }
            let items: Retained<NSArray> = Retained::cast(NSArray::from_vec(vec![NSString::from_str(&text)]));
            let sheet = UIActivityViewController::initWithActivityItems_applicationActivities(
                main.alloc(),
                &items,
                None,
            );
            // An iPad shows it as a bubble, and ends the app if it is not told where.
            if let (Some(bubble), Some(view)) = (sheet.popoverPresentationController(), game.view()) {
                let screen = view.bounds();
                let middle = CGPoint::new(screen.size.width / 2.0, screen.size.height / 2.0);
                bubble.setSourceView(Some(&view));
                bubble.setSourceRect(CGRect::new(middle, CGSize::new(0.0, 0.0)));
                bubble.setPermittedArrowDirections(UIPopoverArrowDirection::empty());
            }
            game.presentViewController_animated_completion(&sheet, true, None);
        }
    });
}

/// What holds the game's picture, for other screens to come up over.
// The game has one window and no scenes: winit makes none.
#[allow(deprecated)]
fn game_screen(main: MainThreadMarker) -> Option<Retained<UIViewController>> {
    UIApplication::sharedApplication(main).windows().first()?.rootViewController()
}
