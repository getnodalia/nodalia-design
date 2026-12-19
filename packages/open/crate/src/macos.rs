//! macOS: documents opened from Finder, the Dock icon or `open -a App file`.
//!
//! None of those put a path on the command line. LaunchServices sends the app a
//! `kAEOpenDocuments` Apple event (`aevt`/`odoc`), cold launch included, and the app answers
//! "cannot open files in this format" if nothing handles it. winit owns the `NSApplicationDelegate`,
//! so this registers an `NSAppleEventManager` handler of its own and leaves the delegate alone. It
//! is registered at once, before the event loop starts, and again when AppKit posts
//! `NSApplicationWillFinishLaunchingNotification`, because AppKit installs its own default
//! handlers while it finishes launching and the launch event arrives right after.
//!
//! Objective-C interop needs `unsafe`; it is all here, behind a safe main-thread API, so the apps
//! keep `unsafe_code = "forbid"`. The approach is that of the `fmv-macos-events` crate
//! (MIT OR Apache-2.0, by the FastMarkdownViewer authors), which this module replaces.

#![allow(unsafe_code)]

use std::path::PathBuf;

use objc2::rc::Retained;
use objc2::{define_class, msg_send, sel, DefinedClass, MainThreadOnly};
use objc2_app_kit::NSApplication;
use objc2_foundation::{
    ns_string, MainThreadMarker, NSAppleEventDescriptor, NSAppleEventManager, NSNotification,
    NSNotificationCenter, NSObject, NSObjectProtocol,
};

use crate::inbox::{Inbox, Request};

/// What the handler needs: where to put requests and whether it also takes over the quit event.
struct Ivars {
    inbox: Inbox,
    handle_quit: bool,
    handle_reopen: bool,
}

define_class!(
    // SAFETY: NSObject has no subclass invariants; the callbacks and the ivars stay on the main thread.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    struct Handler;

    unsafe impl NSObjectProtocol for Handler {}

    impl Handler {
        #[unsafe(method(installHandlers:))]
        fn will_finish(&self, _notification: &NSNotification) {
            self.register();
        }

        // SAFETY: Apple-event handler selectors take two NSAppleEventDescriptor objects and return void.
        #[unsafe(method(openDocuments:withReplyEvent:))]
        fn open(&self, event: &NSAppleEventDescriptor, _reply: &NSAppleEventDescriptor) {
            // SAFETY: keyDirectObject ('----') is an AEKeyword (u32); Cocoa returns a nullable descriptor.
            let list: Option<Retained<NSAppleEventDescriptor>> = unsafe { msg_send![event, paramDescriptorForKeyword: fourcc(*b"----")] };
            let Some(list) = list else { return };
            let paths: Vec<PathBuf> = (1..=list.numberOfItems())
                .filter_map(|index| {
                    let url = list.descriptorAtIndex(index)?.fileURLValue()?;
                    if !url.isFileURL() {
                        return None;
                    }
                    Some(PathBuf::from(url.path()?.to_string()))
                })
                .collect();
            if !paths.is_empty() {
                self.ivars().inbox.push(Request::Open(paths));
            }
        }

        #[unsafe(method(quitApplication:withReplyEvent:))]
        fn quit(&self, _event: &NSAppleEventDescriptor, _reply: &NSAppleEventDescriptor) {
            // A synchronous file chooser runs a nested AppKit loop; end it so the queued request
            // can reach the app's own loop.
            let app = NSApplication::sharedApplication(self.mtm());
            if app.modalWindow().is_some() {
                app.abortModal();
            }
            self.ivars().inbox.push(Request::Quit);
        }

        // SAFETY: same two-descriptor signature as the other Apple-event handlers.
        #[unsafe(method(reopenApplication:withReplyEvent:))]
        fn reopen(&self, _event: &NSAppleEventDescriptor, _reply: &NSAppleEventDescriptor) {
            // The app may be hidden (Cmd+H) or have no window: AppKit would unhide it, and ours
            // replaces that handler, so do it here before the app is asked for a window.
            let app = NSApplication::sharedApplication(self.mtm());
            app.unhide(None);
            self.ivars().inbox.push_reopen();
        }
    }
);

fn fourcc(code: [u8; 4]) -> u32 {
    u32::from_be_bytes(code)
}

impl Handler {
    fn register(&self) {
        let manager = NSAppleEventManager::sharedAppleEventManager();
        // SAFETY: both selectors have Apple's required two-descriptor signature. The owner keeps
        // `self` alive until the event loop has stopped, and unregisters it first (`Drop`).
        unsafe {
            let _: () = msg_send![&*manager, setEventHandler: self,
                andSelector: sel!(openDocuments:withReplyEvent:),
                forEventClass: fourcc(*b"aevt"), andEventID: fourcc(*b"odoc")];
            if self.ivars().handle_quit {
                let _: () = msg_send![&*manager, setEventHandler: self,
                    andSelector: sel!(quitApplication:withReplyEvent:),
                    forEventClass: fourcc(*b"aevt"), andEventID: fourcc(*b"quit")];
            }
            if self.ivars().handle_reopen {
                let _: () = msg_send![&*manager, setEventHandler: self,
                    andSelector: sel!(reopenApplication:withReplyEvent:),
                    forEventClass: fourcc(*b"aevt"), andEventID: fourcc(*b"rapp")];
            }
        }
    }
}

/// Keeps the handlers registered; hold it on the main thread until the event loop returns.
pub(crate) struct Registration(Retained<Handler>);

impl Registration {
    /// Register the handlers; `None` when not on the main thread (the files then only arrive on
    /// the command line, which macOS does not use for Finder launches).
    pub(crate) fn install(
        inbox: Inbox,
        handle_quit: bool,
        handle_reopen: bool,
    ) -> Option<Registration> {
        let mtm = MainThreadMarker::new()?;
        let allocated = Handler::alloc(mtm).set_ivars(Ivars {
            inbox,
            handle_quit,
            handle_reopen,
        });
        // SAFETY: NSObject's `init` completes the initialisation of our allocated subclass.
        let handler: Retained<Handler> = unsafe { msg_send![super(allocated), init] };
        // SAFETY: `installHandlers:` takes the notification and returns void; the observer is
        // removed in `Drop` before the handler is released.
        unsafe {
            NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
                &handler,
                sel!(installHandlers:),
                Some(ns_string!("NSApplicationWillFinishLaunchingNotification")),
                None,
            );
        }
        handler.register();
        Some(Registration(handler))
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        // SAFETY: removes the exact observer and the event selectors registered above.
        unsafe {
            NSNotificationCenter::defaultCenter().removeObserver(&self.0);
            let manager = NSAppleEventManager::sharedAppleEventManager();
            for id in [*b"odoc", *b"quit", *b"rapp"] {
                let _: () = msg_send![&*manager, removeEventHandlerForEventClass: fourcc(*b"aevt"), andEventID: fourcc(id)];
            }
        }
    }
}
