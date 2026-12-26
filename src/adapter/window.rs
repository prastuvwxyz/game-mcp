//! The window of an app made by [`crate::app`]: macOS's own web view, and nothing around it.

use std::{fs, path::Path};

use anyhow::{Context, Result};
use objc2::{
    MainThreadMarker, MainThreadOnly, define_class, msg_send, rc::Retained,
    runtime::ProtocolObject, sel,
};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate, NSBackingStoreType,
    NSMenu, NSMenuItem, NSWindow, NSWindowStyleMask,
};
use objc2_foundation::{
    NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, NSURL, NSURLRequest,
};
use objc2_web_kit::{WKWebView, WKWebViewConfiguration};

use super::{app, web::server::StaticServer};

define_class!(
    // SAFETY: NSObject asks nothing of its subclasses, and this one has no Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    struct Delegate;

    // SAFETY: NSObjectProtocol asks nothing more.
    unsafe impl NSObjectProtocol for Delegate {}

    // SAFETY: the signature is the one of the protocol.
    unsafe impl NSApplicationDelegate for Delegate {
        #[unsafe(method(applicationShouldTerminateAfterLastWindowClosed:))]
        fn closes_with_its_window(&self, _: &NSApplication) -> bool {
            true
        }
    }
);

/// Shows the game until its window is closed.
pub fn show(game: &Path) -> Result<()> {
    let main = MainThreadMarker::new().context("a window needs the main thread")?;
    let page = fs::read_to_string(game.join("index.html"))?;
    let name = app::title(&page).unwrap_or_else(|| "Game".to_owned());
    // The usual port is taken when the game is open twice; the second one then has no saves.
    let server =
        StaticServer::start(game, app::port(&name)).or_else(|_| StaticServer::start(game, 0))?;
    let url = NSURL::URLWithString(&NSString::from_str(&server.url())).context("a bad address")?;

    let application = NSApplication::sharedApplication(main);
    application.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    // SAFETY: a plain init of a class without fields.
    let delegate: Retained<Delegate> = unsafe { msg_send![Delegate::alloc(main), init] };
    application.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    application.setMainMenu(Some(&menu(main, &name)));

    let frame = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1280.0, 720.0));
    let style = NSWindowStyleMask::Titled
        | NSWindowStyleMask::Closable
        | NSWindowStyleMask::Miniaturizable
        | NSWindowStyleMask::Resizable;
    // SAFETY: called on the main thread, and the window is not released when it closes (below).
    let window = unsafe {
        let window = NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(main),
            frame,
            style,
            NSBackingStoreType::Buffered,
            false,
        );
        window.setReleasedWhenClosed(false);
        window
    };
    window.setTitle(&NSString::from_str(&name));
    // SAFETY: called on the main thread with objects that live until the program ends.
    let view = unsafe {
        let view = WKWebView::initWithFrame_configuration(
            WKWebView::alloc(main),
            frame,
            &WKWebViewConfiguration::new(main),
        );
        view.loadRequest(&NSURLRequest::requestWithURL(&url));
        view
    };
    window.setContentView(Some(&view));
    window.center();
    window.setFrameAutosaveName(&NSString::from_str("game")); // it opens where it was left
    window.makeKeyAndOrderFront(None);
    window.makeFirstResponder(Some(&view)); // or the keys do not reach the game
    #[allow(deprecated)]
    // the newer one does not bring an app to the front that is started from a shell
    application.activateIgnoringOtherApps(true);
    application.run();
    Ok(())
}

/// One menu, so that Cmd+Q, Cmd+W and Cmd+Ctrl+F work.
fn menu(main: MainThreadMarker, name: &str) -> Retained<NSMenu> {
    let bar = NSMenu::new(main);
    let entry = NSMenuItem::new(main);
    let menu = NSMenu::new(main);
    for (title, action, key) in [
        (
            "Full Screen".to_owned(),
            sel!(toggleFullScreen:),
            "f", // with Ctrl, see below
        ),
        ("Close".to_owned(), sel!(performClose:), "w"),
        (format!("Quit {name}"), sel!(terminate:), "q"),
    ] {
        // SAFETY: the actions exist on NSWindow and NSApplication, which are in the responder chain.
        let item = unsafe {
            menu.addItemWithTitle_action_keyEquivalent(
                &NSString::from_str(&title),
                Some(action),
                &NSString::from_str(key),
            )
        };
        if key == "f" {
            use objc2_app_kit::NSEventModifierFlags as Keys;
            item.setKeyEquivalentModifierMask(Keys::Command | Keys::Control);
        }
    }
    entry.setSubmenu(Some(&menu));
    bar.addItem(&entry);
    bar
}
