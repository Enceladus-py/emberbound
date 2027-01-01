//! What the game asks of an iPhone or iPad: iOS's counterpart to `activity`.
//!
//! UIKit is only for the main thread, where the game's systems may not be:
//! each call here is left for that thread's next turn.

use std::cell::RefCell;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject};
use objc2::{msg_send, msg_send_id};
use objc2_foundation::{
    CGPoint, CGRect, CGSize, MainThreadMarker, NSArray, NSDictionary, NSError, NSString, NSURL,
};
use objc2_ui_kit::{
    UIActivityViewController, UIApplication, UIColor, UIImpactFeedbackGenerator, UIImpactFeedbackStyle,
    UIPopoverArrowDirection, UIView, UIViewAutoresizing, UIViewController,
};

pub(crate) fn on_main(work: impl FnOnce(MainThreadMarker) + Send + 'static) {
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
pub(crate) fn game_screen(main: MainThreadMarker) -> Option<Retained<UIViewController>> {
    UIApplication::sharedApplication(main).windows().first()?.rootViewController()
}

// There is no binding for it that goes with winit's version of the others.
#[link(name = "WebKit", kind = "framework")]
unsafe extern "C" {}

/// How long the page over the game has to fade once it is told.
const FADE: Duration = Duration::from_millis(1500);

thread_local! {
    /// The page over the game. Only the main thread's is ever used.
    static COVER: RefCell<Option<Retained<UIView>>> = const { RefCell::new(None) };
}

/// Shows a web page over the whole game, until [`uncover`].
pub fn cover(page: String) {
    on_main(move |main| {
        #[allow(deprecated)] // As in `game_screen`.
        let windows = UIApplication::sharedApplication(main).windows();
        let Some(window) = windows.first() else { return };
        let Some(class) = AnyClass::get("WKWebView") else { return };
        // SAFETY: on the main thread, and as `WKWebView`, a `UIView`, and its scroll view declare these.
        unsafe {
            let web: Allocated<UIView> = msg_send_id![class, alloc];
            let web: Option<Retained<UIView>> = msg_send_id![web, initWithFrame: window.bounds()];
            let Some(web) = web else { return };
            web.setAutoresizingMask(UIViewAutoresizing::FlexibleWidth | UIViewAutoresizing::FlexibleHeight);
            // Dark until the page is there: it takes a moment, and the game may be quicker.
            web.setOpaque(false);
            web.setBackgroundColor(Some(&UIColor::blackColor()));
            let scroll: Retained<UIView> = msg_send_id![&web, scrollView];
            // `UIScrollViewContentInsetAdjustmentNever`: under the notch too.
            let _: () = msg_send![&scroll, setContentInsetAdjustmentBehavior: 2isize];
            let _: Option<Retained<AnyObject>> = msg_send_id![
                &web,
                loadHTMLString: &*NSString::from_str(&page),
                baseURL: None::<&NSURL>
            ];
            window.addSubview(&web);
            COVER.set(Some(web));
        }
    });
}

/// Runs `script` in the page [`cover`] shows, gives it a moment to fade and
/// takes it away.
pub fn uncover(script: &str) {
    let script = script.to_owned();
    on_main(move |_| {
        COVER.with_borrow(|web| {
            let Some(web) = web else { return };
            // SAFETY: on the main thread, where a `WKWebView` tells this.
            if unsafe { msg_send![web, isLoading] } {
                // The game was quicker than its loading screen: nothing to fade.
                web.setHidden(true);
                return;
            }
            // SAFETY: a colour that is always there.
            let clear = unsafe { UIColor::clearColor() };
            web.setBackgroundColor(Some(&clear));
            // SAFETY: on the main thread, with nothing to call back.
            let _: () = unsafe {
                msg_send![
                    web,
                    evaluateJavaScript: &*NSString::from_str(&script),
                    completionHandler: None::<&block2::Block<dyn Fn(*mut AnyObject, *mut NSError)>>
                ]
            };
        });
    });
    let Ok(then) = dispatch2::DispatchTime::try_from(FADE) else { return };
    let taken = dispatch2::DispatchQueue::main().after(then, || {
        if let Some(web) = COVER.take() {
            // SAFETY: on the main thread, whose cover this is.
            unsafe { web.removeFromSuperview() };
        }
    });
    if taken.is_err() {
        bevy::log::warn!("the loading screen could not be taken away");
    }
}

/// [`notch`]'s last answer from the main thread, as bits.
static NOTCH: AtomicU32 = AtomicU32::new(0);

/// How far the camera cut-out and the round corners reach in from the left or
/// right edge, whichever is farther, in points: as it was at the last call,
/// for each call only asks anew.
pub fn notch() -> f32 {
    on_main(|main| {
        let Some(view) = game_screen(main).and_then(|game| game.view()) else { return };
        let edges = view.safeAreaInsets();
        NOTCH.store((edges.left.max(edges.right) as f32).to_bits(), Ordering::Relaxed);
    });
    f32::from_bits(NOTCH.load(Ordering::Relaxed))
}
