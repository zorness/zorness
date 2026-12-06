//! Zorness UI — GPUI-native rewrite of the DeepSeek Harness web UI.
//! Mirrors DSH web screens: chat, goals, tools, sessions, settings, profiles.

use anyhow::Result;
use gpui::*;
use gpui_rsx::rsx;
use zorness_js::JsEngine;

/// Application state shared across screens.
pub struct AppState {
    pub js_engine: JsEngine,
    pub active_screen: Screen,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Chat,
    Goals,
    Tools,
    Sessions,
    Settings,
    Profiles,
}

impl Default for Screen {
    fn default() -> Self {
        Screen::Chat
    }
}

impl AppState {
    pub fn new() -> Result<Self> {
        Ok(Self {
            js_engine: JsEngine::new()?,
            active_screen: Screen::default(),
        })
    }

    pub fn eval_js(&mut self, source: &str) -> Result<String> {
        self.js_engine.eval(source)
    }
}

/// Render the active screen.
pub fn render(cx: &mut Context<AppState>) -> impl IntoElement {
    match cx.active_screen {
        Screen::Chat => chat_view(cx),
        Screen::Goals => goals_view(cx),
        Screen::Tools => tools_view(cx),
        Screen::Sessions => sessions_view(cx),
        Screen::Settings => settings_view(cx),
        Screen::Profiles => profiles_view(cx),
    }
}

/// Sidebar navigation mirroring DSH web sidebar.
fn sidebar(cx: &mut Context<AppState>) -> impl IntoElement {
    rsx! {
        <div class="sidebar">
            {nav_item(cx, "Chat", Screen::Chat)}
            {nav_item(cx, "Goals", Screen::Goals)}
            {nav_item(cx, "Tools", Screen::Tools)}
            {nav_item(cx, "Sessions", Screen::Sessions)}
            {nav_item(cx, "Settings", Screen::Settings)}
            {nav_item(cx, "Profiles", Screen::Profiles)}
        </div>
    }
}

fn nav_item(cx: &mut Context<AppState>, label: &str, screen: Screen) -> impl IntoElement {
    let active = cx.active_screen == screen;
    rsx! {
        <button
            class={if active { "nav-item active" } else { "nav-item" }}
            onclick=move |_| cx.active_screen = screen
        >
            {label}
        </button>
    }
}

fn chat_view(cx: &mut Context<AppState>) -> impl IntoElement {
    rsx! {
        <div class="screen chat-screen">
            <header class="header">{ "DSH — Chat" }</header>
            <div class="messages">{ "Messages area" }</div>
            <div class="input-area">{ "Message input" }</div>
        </div>
    }
}

fn goals_view(cx: &mut Context<AppState>) -> impl IntoElement {
    rsx! {
        <div class="screen goals-screen">
            <header class="header">{ "DSH — Goals" }</header>
            <div class="goals-list">{ "Goal list" }</div>
        </div>
    }
}

fn tools_view(cx: &mut Context<AppState>) -> impl IntoElement {
    rsx! {
        <div class="screen tools-screen">
            <header class="header">{ "DSH — Tools" }</header>
            <div class="tools-list">{ "Tool list" }</div>
        </div>
    }
}

fn sessions_view(cx: &mut Context<AppState>) -> impl IntoElement {
    rsx! {
        <div class="screen sessions-screen">
            <header class="header">{ "DSH — Sessions" }</header>
            <div class="sessions-list">{ "Session list" }</div>
        </div>
    }
}

fn settings_view(cx: &mut Context<AppState>) -> impl IntoElement {
    rsx! {
        <div class="screen settings-screen">
            <header class="header">{ "DSH — Settings" }</header>
            <div class="settings-list">{ "Settings" }</div>
        </div>
    }
}

fn profiles_view(cx: &mut Context<AppState>) -> impl IntoElement {
    rsx! {
        <div class="screen profiles-screen">
            <header class="header">{ "DSH — Profiles" }</header>
            <div class="profiles-list">{ "Profiles" }</div>
        </div>
    }
}
