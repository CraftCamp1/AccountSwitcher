//! Fills the Riot Client's sign-in form through UI Automation and presses its sign-in button.
//!
//! No keystrokes are simulated: the text is set on the username and password boxes directly
//! (checked on 5 Dec 2026 against client v143.0.18: the client's sign-in button enables as for
//! typed text), so nothing can land in another window if focus moves. The form's controls are
//! found by the ids the client gives them: `username`, `password` and `remember-me`.

use std::time::{Duration, Instant};

use windows::core::BSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomationCacheRequest, IUIAutomationCondition, IUIAutomationElement,
    IUIAutomationInvokePattern, IUIAutomationTogglePattern, IUIAutomationValuePattern, ToggleState_On,
    TreeScope_Descendants, UIA_AutomationIdPropertyId, UIA_ButtonControlTypeId, UIA_ClassNamePropertyId,
    UIA_ControlTypePropertyId, UIA_InvokePatternId, UIA_IsEnabledPropertyId, UIA_IsPasswordPropertyId,
    UIA_TogglePatternId, UIA_ValuePatternId,
};
use windows::Win32::UI::WindowsAndMessaging::{IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE};

use crate::creds::{wipe, Secret};

pub const USERNAME_ID: &str = "username";
pub const PASSWORD_ID: &str = "password";
pub const REMEMBER_ID: &str = "remember-me";
/// The sign-in arrow button has no name or id; its class list includes this.
pub const SUBMIT_CLASS: &str = "icon-button";

pub struct Form {
    pub window: HWND,
    root: IUIAutomationElement,
    username: IUIAutomationElement,
    password: IUIAutomationElement,
}

/// What `probe` saw, for diagnostics. Never includes field contents.
#[derive(Debug, Default)]
pub struct Probe {
    pub username: bool,
    pub password_is_masked: bool,
    pub remember_on: Option<bool>,
    pub submit_enabled: Option<bool>,
}

pub enum WaitError {
    /// No sign-in form appeared. `window` says whether a client window was seen at all.
    Timeout { window: bool },
}

pub struct Automation {
    uia: IUIAutomation,
    form_cond: IUIAutomationCondition,
    form_cache: IUIAutomationCacheRequest,
    button_cond: IUIAutomationCondition,
    button_cache: IUIAutomationCacheRequest,
}

/// Clears a BSTR's characters before it is freed. Used for anything holding a password.
fn wipe_bstr(b: &BSTR) {
    let len = b.len();
    if len > 0 {
        let p = b.as_ptr() as *mut u16;
        wipe(unsafe { std::slice::from_raw_parts_mut(p, len) });
    }
}

impl Automation {
    /// Needs COM initialized on the calling thread.
    pub fn new() -> Result<Self, String> {
        let err = |e: windows::core::Error| format!("Windows UI Automation isn't available ({}).", e.code());
        unsafe {
            let uia: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).map_err(err)?;
            let c_user =
                uia.CreatePropertyCondition(UIA_AutomationIdPropertyId, &VARIANT::from(USERNAME_ID)).map_err(err)?;
            let c_pass =
                uia.CreatePropertyCondition(UIA_AutomationIdPropertyId, &VARIANT::from(PASSWORD_ID)).map_err(err)?;
            let form_cond = uia.CreateOrCondition(&c_user, &c_pass).map_err(err)?;
            let form_cache = uia.CreateCacheRequest().map_err(err)?;
            form_cache.AddProperty(UIA_AutomationIdPropertyId).map_err(err)?;
            form_cache.AddProperty(UIA_IsPasswordPropertyId).map_err(err)?;

            let button_cond = uia
                .CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(UIA_ButtonControlTypeId.0))
                .map_err(err)?;
            let button_cache = uia.CreateCacheRequest().map_err(err)?;
            button_cache.AddProperty(UIA_ClassNamePropertyId).map_err(err)?;
            button_cache.AddProperty(UIA_IsEnabledPropertyId).map_err(err)?;
            button_cache.AddPattern(UIA_InvokePatternId).map_err(err)?;

            Ok(Automation { uia, form_cond, form_cache, button_cond, button_cache })
        }
    }

    fn by_id(&self, root: &IUIAutomationElement, id: &str) -> Option<IUIAutomationElement> {
        unsafe {
            let cond = self.uia.CreatePropertyCondition(UIA_AutomationIdPropertyId, &VARIANT::from(id)).ok()?;
            root.FindFirst(TreeScope_Descendants, &cond).ok()
        }
    }

    /// Finds the submit button and its cached enabled state in a single cross-process COM call.
    fn submit_button_cached(&self, root: &IUIAutomationElement) -> Option<(IUIAutomationElement, bool)> {
        unsafe {
            let all = root.FindAllBuildCache(TreeScope_Descendants, &self.button_cond, &self.button_cache).ok()?;
            for i in 0..all.Length().unwrap_or(0) {
                let Ok(b) = all.GetElement(i) else { continue };
                let class = b.CachedClassName().map(|c| c.to_string()).unwrap_or_default();
                if class.split_whitespace().any(|c| c == SUBMIT_CLASS) {
                    let enabled = b.CachedIsEnabled().is_ok_and(|e| e.as_bool());
                    return Some((b, enabled));
                }
            }
            None
        }
    }

    /// The sign-in form in `window`, if that window is showing it.
    /// Uses a single cached FindAllBuildCache traversal instead of separate per-field COM calls.
    pub fn form(&self, window: HWND) -> Option<Form> {
        unsafe {
            // A minimized Chromium window exposes no page content.
            if IsIconic(window).as_bool() {
                let _ = ShowWindow(window, SW_RESTORE);
            }
            let root = self.uia.ElementFromHandle(window).ok()?;
            let found = root.FindAllBuildCache(TreeScope_Descendants, &self.form_cond, &self.form_cache).ok()?;
            let mut username = None;
            let mut password = None;
            for i in 0..found.Length().unwrap_or(0) {
                let Ok(el) = found.GetElement(i) else { continue };
                let id = el.CachedAutomationId().map(|s| s.to_string()).unwrap_or_default();
                if id == USERNAME_ID && username.is_none() {
                    username = Some(el);
                } else if id == PASSWORD_ID && password.is_none() {
                    // Only a masked password box counts: never put a password in a visible field.
                    if !el.CachedIsPassword().ok()?.as_bool() {
                        return None;
                    }
                    password = Some(el);
                }
                if username.is_some() && password.is_some() {
                    break;
                }
            }
            Some(Form { window, root, username: username?, password: password? })
        }
    }

    /// Polls `windows()` until one shows the sign-in form or `timeout` passes.
    pub fn wait_for_form(&self, windows: impl Fn() -> Vec<HWND>, timeout: Duration) -> Result<Form, WaitError> {
        let deadline = Instant::now() + timeout;
        let mut seen = false;
        let mut sleep_ms = 50u64;
        loop {
            let mut had_window = false;
            for w in windows() {
                if !seen {
                    // Client window just appeared: poll briskly for the form to render.
                    sleep_ms = 50;
                }
                seen = true;
                had_window = true;
                if let Some(f) = self.form(w) {
                    return Ok(f);
                }
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(WaitError::Timeout { window: seen });
            }
            std::thread::sleep(Duration::from_millis(sleep_ms).min(left));
            let cap = if had_window { 150 } else { 200 };
            sleep_ms = (sleep_ms + 25).min(cap);
        }
    }

    /// The form once the page has stopped changing: the same boxes found twice in a row, 300 ms
    /// apart (the page can re-render just after it first appears). None if the form went away.
    pub fn settled(&self, first: Form) -> Option<Form> {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut last = first;
        loop {
            std::thread::sleep(Duration::from_millis(300));
            let now = self.form(last.window)?;
            let same = |a: &IUIAutomationElement, b: &IUIAutomationElement| {
                unsafe { self.uia.CompareElements(a, b) }.is_ok_and(|s| s.as_bool())
            };
            if (same(&now.username, &last.username) && same(&now.password, &last.password))
                || Instant::now() >= deadline
            {
                return Some(now);
            }
            last = now;
        }
    }

    /// Puts the username and password in the form, unticks "Stay signed in" and presses the
    /// sign-in button. Returns once the button is pressed; what follows (CAPTCHA, 2FA) is the
    /// user's.
    pub fn fill_and_submit(&self, form: &Form, username: &str, password: &Secret) -> Result<(), String> {
        let lost = || "The Riot sign-in screen changed while filling it in. Try again.".to_string();
        unsafe {
            let user_box: IUIAutomationValuePattern =
                form.username.GetCurrentPatternAs(UIA_ValuePatternId).map_err(|_| lost())?;
            let pass_box: IUIAutomationValuePattern =
                form.password.GetCurrentPatternAs(UIA_ValuePatternId).map_err(|_| lost())?;

            user_box.SetValue(&BSTR::from(username)).map_err(|_| lost())?;
            let secret = BSTR::from_wide(password.as_wide());
            let set = pass_box.SetValue(&secret);
            wipe_bstr(&secret);
            drop(secret);
            set.map_err(|_| lost())?;

            // Read back: the username exactly, the password by length only. Chromium applies the
            // values asynchronously, so give it a moment.
            let deadline = Instant::now() + Duration::from_secs(3);
            let mut wait_ms = 30u64;
            loop {
                let typed_user = user_box.CurrentValue().map_err(|_| lost())?;
                let typed_pass = pass_box.CurrentValue().map_err(|_| lost())?;
                let pass_len = typed_pass.len();
                wipe_bstr(&typed_pass);
                if typed_user.iter().copied().eq(username.encode_utf16()) && pass_len == password.len() {
                    break;
                }
                let left = deadline.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    return Err("The Riot Client didn't accept the sign-in details. Try again.".into());
                }
                std::thread::sleep(Duration::from_millis(wait_ms).min(left));
                wait_ms = (wait_ms + 20).min(100);
            }

            // With "Stay signed in" ticked the next launch skips this screen, which would stop the
            // next switch.
            if let Some(remember) = self.by_id(&form.root, REMEMBER_ID) {
                if let Ok(t) = remember.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId) {
                    if t.CurrentToggleState().is_ok_and(|s| s == ToggleState_On) {
                        let _ = t.Toggle();
                    }
                }
            }

            // The button enables once the client has taken the input.
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut wait_ms = 30u64;
            loop {
                if let Some((b, true)) = self.submit_button_cached(&form.root) {
                    let invoke: IUIAutomationInvokePattern = b
                        .GetCachedPatternAs(UIA_InvokePatternId)
                        .or_else(|_| b.GetCurrentPatternAs(UIA_InvokePatternId))
                        .map_err(|_| lost())?;
                    invoke.Invoke().map_err(|_| lost())?;
                    let _ = SetForegroundWindow(form.window);
                    return Ok(());
                }
                let left = deadline.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    let _ = SetForegroundWindow(form.window);
                    return Err("Your details are filled in, but the sign-in button didn't respond. Press Enter in the Riot Client.".into());
                }
                std::thread::sleep(Duration::from_millis(wait_ms).min(left));
                wait_ms = (wait_ms + 20).min(100);
            }
        }
    }

    /// The value of the control with `id` in `window` (used by the stand-in check).
    pub fn value_of(&self, window: HWND, id: &str) -> Option<String> {
        unsafe {
            let root = self.uia.ElementFromHandle(window).ok()?;
            let v: IUIAutomationValuePattern = self.by_id(&root, id)?.GetCurrentPatternAs(UIA_ValuePatternId).ok()?;
            v.CurrentValue().ok().map(|b| b.to_string())
        }
    }

    /// Reports what the form exposes without changing anything.
    pub fn probe(&self, window: HWND) -> Probe {
        let mut p = Probe::default();
        let Some(f) = self.form(window) else { return p };
        p.username = true;
        p.password_is_masked = true;
        unsafe {
            p.remember_on = self
                .by_id(&f.root, REMEMBER_ID)
                .and_then(|r| r.GetCurrentPatternAs::<IUIAutomationTogglePattern>(UIA_TogglePatternId).ok())
                .and_then(|t| t.CurrentToggleState().ok())
                .map(|s| s == ToggleState_On);
            p.submit_enabled = self.submit_button_cached(&f.root).map(|(_, enabled)| enabled);
        }
        p
    }
}
