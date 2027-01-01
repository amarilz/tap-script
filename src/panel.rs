use crate::Status;
use anyhow::{Context, Result};
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_foundation::{NSDate, NSDefaultRunLoopMode, NSPoint, NSRect, NSSize, NSString};
use std::sync::mpsc;

fn rect(x: f64, y: f64, width: f64, height: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(width, height))
}

fn label(mtm: MainThreadMarker, frame: NSRect) -> objc2::rc::Retained<NSTextField> {
    let field = NSTextField::labelWithString(&NSString::from_str(""), mtm);
    field.setFrame(frame);
    field.setFont(Some(&NSFont::monospacedSystemFontOfSize_weight(14., 0.3)));
    field.setTextColor(Some(&NSColor::whiteColor()));
    field.setAlignment(NSTextAlignment::Center);
    field
}

pub fn run(work: impl FnOnce(&dyn Fn(Status)) -> Result<()> + Send + 'static) -> Result<()> {
    let mtm = MainThreadMarker::new().context("AppKit requires the main thread")?;
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    app.finishLaunching();
    let screen = NSScreen::mainScreen(mtm)
        .context("No display")?
        .visibleFrame();
    let frame = rect(
        screen.origin.x + (screen.size.width - 236.) / 2.,
        screen.origin.y + 44.,
        236.,
        46.,
    );
    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        frame,
        NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    panel.setLevel(NSFloatingWindowLevel);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    panel.setIgnoresMouseEvents(true);
    panel.setHidesOnDeactivate(false);
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(true);
    let view = panel.contentView().context("Missing panel content")?;
    view.setWantsLayer(true);
    let layer = view.layer().context("Missing panel layer")?;
    layer.setCornerRadius(23.);
    layer.setBackgroundColor(Some(
        &NSColor::colorWithSRGBRed_green_blue_alpha(0.09, 0.1, 0.12, 0.96).CGColor(),
    ));
    let dot = label(mtm, rect(14., 13., 24., 20.));
    dot.setTextColor(Some(&NSColor::systemRedColor()));
    dot.setStringValue(&NSString::from_str("●"));
    let text = label(mtm, rect(10., 13., 216., 20.));
    let meter = label(mtm, rect(114., 13., 105., 20.));
    meter.setTextColor(Some(&NSColor::systemMintColor()));
    view.addSubview(&dot);
    view.addSubview(&text);
    view.addSubview(&meter);
    let (sender, receiver) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        work(&|status| {
            let _ = sender.send(status);
        })
    });
    let pump = |seconds| {
        let deadline = NSDate::dateWithTimeIntervalSinceNow(seconds);
        objc2::rc::autoreleasepool(|_| {
            while let Some(event) = app.nextEventMatchingMask_untilDate_inMode_dequeue(
                NSEventMask::Any,
                Some(&deadline),
                unsafe { NSDefaultRunLoopMode },
                true,
            ) {
                app.sendEvent(&event);
            }
            app.updateWindows();
        });
    };
    let mut level = 0f32;
    loop {
        let finished = worker.is_finished();
        for status in receiver.try_iter() {
            let recording = matches!(status, Status::Recording { .. });
            dot.setHidden(!recording);
            meter.setHidden(!recording);
            text.setFrame(if recording {
                rect(39., 13., 72., 20.)
            } else {
                rect(10., 13., 216., 20.)
            });
            let message = match status {
                Status::Recording {
                    seconds,
                    level: rms,
                } => {
                    level = (rms.sqrt() * 2.8).max(level * 0.72).min(1.);
                    let bars: String = [0.45, 0.72, 1., 0.68, 0.9, 0.55, 0.35]
                        .iter()
                        .map(|weight| {
                            "▁▂▃▄▅▆▇█"
                                .chars()
                                .nth((level * weight * 7.).round() as usize)
                                .unwrap()
                        })
                        .collect();
                    meter.setStringValue(&NSString::from_str(&bars));
                    format!("{:02}:{:02}", seconds / 60, seconds % 60)
                }
                Status::Downloading => "Downloading model…".into(),
                Status::Transcribing => "Transcribing…".into(),
                Status::Pasted => "✓ Pasted".into(),
                Status::Empty => "No speech detected".into(),
            };
            text.setStringValue(&NSString::from_str(&message));
            if !panel.isVisible() {
                panel.orderFrontRegardless();
            }
        }
        if finished {
            break;
        }
        pump(0.02);
    }
    let result = worker
        .join()
        .map_err(|_| anyhow::anyhow!("Dictation failed"))?;
    if result.is_err() {
        dot.setHidden(true);
        meter.setHidden(true);
        text.setFrame(rect(10., 13., 216., 20.));
        text.setStringValue(&NSString::from_str("Dictation failed"));
        panel.orderFrontRegardless();
    }
    pump(if result.is_ok() { 0.8 } else { 2. });
    panel.orderOut(None);
    result
}
