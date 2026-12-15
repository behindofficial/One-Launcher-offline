use bytes::Bytes;
use chrono::{DateTime, Utc};
use freya::animation::{AnimNum, Function, OnFinish, use_animation};
use freya::prelude::*;
use freya::query::{MutationCapability, MutationStateData, UseMutation};
use oneclient_auth::{AccountKind, MinecraftAccount};
use uuid::Uuid;

use super::{section_header, settings_page};
use crate::Route;
use crate::components::{
    Avatar, Button, Icon, IconType, MicrosoftLogin, OverlayPopup, PlayerModel, TextInput,
    use_microsoft_login,
};
use crate::hooks::{
    AddOfflineAccountKeys, RefreshAccountKeys, RemoveAccountKeys, SetDefaultAccountKeys,
    try_accounts, try_default_account, use_accounts, use_add_offline_account, use_current_account,
    use_refresh_account, use_remove_account, use_set_default_account,
};
use crate::i18n::t;
use crate::layout::SearchItem;
use crate::theme::{colors, rounded, text_size};
use crate::ui::border_all_color;

/// The shader scales the model off `res.y` alone so height makes the player bigger width only needs to clear the arms
const MODEL_WIDTH_PX: f32 = 160.;
const MODEL_HEIGHT_PX: f32 = 264.;

const AVATAR_SIZE_PX: f32 = 36.;

#[derive(Clone, PartialEq)]
struct LoadedSkinPreview {
    username: String,
    skin: Option<(Bytes, bool)>,
    cape: Option<Bytes>,
}

#[derive(PartialEq)]
pub struct SettingsAccounts;

impl Component for SettingsAccounts {
    fn render(&self) -> impl IntoElement {
        let accounts_query = use_accounts();
        let default_query = use_current_account();

        let msa = use_microsoft_login();
        let add_offline = use_add_offline_account();
        let set_default = use_set_default_account();
        let remove = use_remove_account();
        let refresh = use_refresh_account();

        let mut username = use_state(String::new);
        let mut show_offline = use_state(|| false);
        let mut closing_offline = use_state(|| false);
        let mut check_pending = use_state(|| false);
        let mut check_status = use_state(|| None::<(bool, String)>);

        let skin_lookup_name = use_state(String::new);
        let mut skin_loading = use_state(|| false);
        let mut skin_status = use_state(|| None::<(bool, String)>);
        let mut loaded_preview = use_state(|| None::<LoadedSkinPreview>);

        use_side_effect(move || {
            if !*closing_offline.read() {
                return;
            }
            match &*add_offline.read().state() {
                MutationStateData::Settled { res: Ok(_), .. } => {
                    closing_offline.set(false);
                    show_offline.set(false);
                    username.set(String::new());
                    check_status.set(None);
                }
                MutationStateData::Settled { res: Err(_), .. } => {
                    closing_offline.set(false);
                }
                _ => {}
            }
        });

        let accounts = try_accounts(&accounts_query).unwrap_or_default();
        let default_account = try_default_account(&default_query);
        let default_id = default_account.as_ref().map(|a| a.id);

        let offline_name = username.read().trim().to_string();
        let offline_uuid = (!offline_name.is_empty())
            .then(|| oneclient_auth::offline_uuid(&offline_name).to_string());

        let offline_error = mutation_err_text(&add_offline);

        let on_confirm_offline = move |_| {
            let name = username.peek().trim().to_string();
            if name.is_empty() {
                return;
            }
            add_offline.mutate(AddOfflineAccountKeys { username: name });
            closing_offline.set(true);
        };

        let on_check_username = move |_| {
            let name = username.peek().trim().to_string();
            if name.is_empty() || *check_pending.peek() {
                return;
            }
            check_pending.set(true);
            check_status.set(None);
            spawn(async move {
                let result = crate::launcher::off_ui(async move {
                    let state = crate::launcher::state().map_err(|e| e.to_string())?;
                    oneclient_auth::lookup_online_username(state.services.requester.http(), &name)
                        .await
                })
                .await;
                check_pending.set(false);
                check_status.set(Some(match result {
                    Ok(Some(found)) => (
                        false,
                        format!(
                            "Used in official Minecraft by {found}. You can still create this offline account."
                        ),
                    ),
                    Ok(None) => (
                        true,
                        "Available — no official Minecraft account uses this username.".to_string(),
                    ),
                    Err(err) => (
                        false,
                        format!("{err} You can still create this offline account."),
                    ),
                }));
            });
        };

        let on_load_skin = move |_| {
            let name = skin_lookup_name.peek().trim().to_string();
            if name.is_empty() || *skin_loading.peek() {
                return;
            }
            skin_loading.set(true);
            skin_status.set(None);
            spawn(async move {
                let result =
                    crate::launcher::off_ui(async move { fetch_official_skin(&name).await }).await;
                skin_loading.set(false);
                match result {
                    Ok(preview) => {
                        let msg = match (&preview.skin, &preview.cape) {
                            (Some(_), Some(_)) => {
                                format!("Loaded skin and cape for {}.", preview.username)
                            }
                            (Some(_), None) => {
                                format!("Loaded skin for {} (no cape equipped).", preview.username)
                            }
                            (None, Some(_)) => {
                                format!("Loaded cape for {} (default skin).", preview.username)
                            }
                            (None, None) => {
                                format!("{} is using the default skin and no cape.", preview.username)
                            }
                        };
                        loaded_preview.set(Some(preview));
                        skin_status.set(Some((true, msg)));
                    }
                    Err(err) => {
                        skin_status.set(Some((false, err)));
                    }
                }
            });
        };

        let mut rows: Vec<Element> = accounts
            .iter()
            .map(|account| {
                AccountRow {
                    id: account.id,
                    username: account.username.clone(),
                    kind: account.kind,
                    expires: account.expires,
                    signed_out: account.needs_sign_in(),
                    is_default: Some(account.id) == default_id,
                    set_default,
                    remove,
                    refresh,
                    sign_in: msa.clone(),
                }
                .into_element()
            })
            .collect();
        if rows.is_empty() {
            rows.push(empty_state());
        }

        settings_page()
            .child(hero(
                default_account,
                msa.pending,
                msa.error.clone(),
                move |_| {
                    check_status.set(None);
                    show_offline.set(true);
                },
                {
                    let msa = msa.clone();
                    move |_| msa.start()
                },
                skin_lookup_name,
                *skin_loading.read(),
                skin_status.read().clone(),
                loaded_preview.read().clone(),
                on_load_skin,
                move |_| {
                    loaded_preview.set(None);
                    skin_status.set(None);
                },
            ))
            .child(section_header(t(
                "oneclient.settings.accounts.section.your_accounts",
            )))
            .children(rows)
            .maybe_child(show_offline.read().then(|| {
                offline_dialog(
                    username,
                    offline_uuid,
                    offline_error,
                    *check_pending.read(),
                    check_status.read().clone(),
                    on_check_username,
                    on_confirm_offline,
                    show_offline,
                )
            }))
            .maybe_child(msa.popup())
            .into_element()
    }
}

fn hero(
    account: Option<MinecraftAccount>,
    microsoft_pending: bool,
    error: Option<String>,
    on_open_offline: impl FnMut(Event<PressEventData>) + 'static,
    on_add_microsoft: impl FnMut(Event<PressEventData>) + 'static,
    skin_lookup_name: State<String>,
    skin_loading: bool,
    skin_status: Option<(bool, String)>,
    loaded_preview: Option<LoadedSkinPreview>,
    on_load_skin: impl FnMut(Event<PressEventData>) + 'static,
    on_reset_skin: impl FnMut(Event<PressEventData>) + 'static,
) -> impl IntoElement {
    let (name, subtitle) = match &account {
        Some(account) if account.needs_sign_in() => (
            account.username.clone(),
            t("oneclient.settings.accounts.hero.signed_out"),
        ),
        Some(account) => (account.username.clone(), kind_label(account.kind)),
        None => (
            t("oneclient.settings.accounts.hero.no_account").to_string(),
            t("oneclient.settings.accounts.hero.no_account_hint"),
        ),
    };
    let has_preview = loaded_preview.is_some();
    let can_load_skin = !skin_loading && !skin_lookup_name.read().trim().is_empty();

    rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(16.)
        .padding(Gaps::new_all(16.))
        .corner_radius(rounded(12.))
        .background(colors::page_elevated())
        .child(model_frame(account.as_ref(), loaded_preview))
        .child(
            rect()
                .vertical()
                .width(Size::flex(1.0))
                .spacing(16.)
                .child(
                    rect()
                        .vertical()
                        .width(Size::fill())
                        .spacing(2.)
                        .child(
                            label()
                                .text(t("oneclient.settings.accounts.hero.active_account"))
                                .font_size(text_size(11.))
                                .font_weight(FontWeight::MEDIUM)
                                .color(colors::fg_secondary()),
                        )
                        .child(
                            label()
                                .text(name)
                                .font_size(text_size(24.))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .max_lines(1)
                                .color(colors::fg_primary()),
                        )
                        .child(
                            label()
                                .text(subtitle)
                                .font_size(text_size(12.))
                                .color(colors::fg_secondary()),
                        ),
                )
                .child(
                    rect()
                        .vertical()
                        .width(Size::fill())
                        .spacing(8.)
                        .child(
                            // The two buttons overflow the ~245px beside the model at the 800px minimum so they wrap
                            rect()
                                .horizontal()
                                .width(Size::fill())
                                .content(Content::wrap_spacing(8.))
                                .spacing(8.)
                                .child(
                                    Button::new()
                                        .primary()
                                        .enabled(!microsoft_pending)
                                        .on_press(on_add_microsoft)
                                        .child(Icon::new(IconType::Globe01).size(16.))
                                        .text(if microsoft_pending {
                                            t("oneclient.settings.accounts.signing_in")
                                        } else {
                                            t("oneclient.settings.accounts.add_microsoft")
                                        }),
                                )
                                .child(
                                    Button::new()
                                        .secondary()
                                        .on_press(on_open_offline)
                                        .child(Icon::new(IconType::Plus).size(16.))
                                        .text(t("oneclient.settings.accounts.add_offline")),
                                ),
                        )
                        .child(
                            rect()
                                .horizontal()
                                .width(Size::fill())
                                .content(Content::Flex)
                                .cross_align(Alignment::Center)
                                .spacing(8.)
                                .child(
                                    rect().width(Size::flex(1.0)).child(
                                        TextInput::new(skin_lookup_name)
                                            .enabled(!skin_loading)
                                            .placeholder("Minecraft username to preview skin & cape"),
                                    ),
                                )
                                .child(
                                    Button::new()
                                        .secondary()
                                        .enabled(can_load_skin)
                                        .on_press(on_load_skin)
                                        .text(if skin_loading {
                                            "Loading..."
                                        } else {
                                            "Load Skin"
                                        }),
                                )
                                .maybe_child(has_preview.then(|| {
                                    Button::new()
                                        .ghost()
                                        .on_press(on_reset_skin)
                                        .text("Reset")
                                        .into_element()
                                })),
                        )
                        .map(skin_status, |el, (ok, msg)| {
                            el.child(hint_line(
                                if ok {
                                    IconType::CheckCircle
                                } else {
                                    IconType::InfoCircle
                                },
                                msg,
                                if ok {
                                    colors::fg_secondary()
                                } else {
                                    colors::danger()
                                },
                            ))
                        })
                        .map(error, |el, msg| {
                            el.child(hint_line(IconType::AlertTriangle, msg, colors::danger()))
                        }),
                ),
        )
        .into_element()
}

fn model_frame(
    account: Option<&MinecraftAccount>,
    loaded_preview: Option<LoadedSkinPreview>,
) -> impl IntoElement {
    let has_model = loaded_preview.is_some() || account.is_some();
    let preview_name = loaded_preview.as_ref().map(|p| p.username.clone());

    rect()
        .vertical()
        .cross_align(Alignment::Center)
        .spacing(6.)
        .child(
            rect()
                .width(Size::px(MODEL_WIDTH_PX))
                .height(Size::px(MODEL_HEIGHT_PX))
                .center()
                .overflow(Overflow::Clip)
                .corner_radius(rounded(12.))
                .background(colors::component_bg())
                .border(border_all_color(1., colors::component_border()))
                .child(match (loaded_preview, account) {
                    (Some(preview), _) => PlayerModel::new(preview.username)
                        .local_only()
                        .skin(preview.skin)
                        .cape(preview.cape)
                        .yaw(-0.5)
                        .width(Size::fill())
                        .height(Size::fill())
                        .into_element(),
                    (None, Some(account)) => {
                        let model_id = if account.is_offline() {
                            format!("offline:{}", account.id)
                        } else {
                            account.id.to_string()
                        };
                        PlayerModel::new(model_id)
                            .yaw(-0.5)
                            .width(Size::fill())
                            .height(Size::fill())
                            .into_element()
                    }
                    (None, None) => Icon::new(IconType::Users01)
                        .size(28.)
                        .color(colors::fg_secondary())
                        .into_element(),
                }),
        )
        .maybe_child(has_model.then(|| {
            let caption = match preview_name {
                Some(name) => format!("{name} · {}", t("oneclient.settings.accounts.drag_to_rotate")),
                None => t("oneclient.settings.accounts.drag_to_rotate").to_string(),
            };
            label()
                .text(caption)
                .font_size(text_size(10.))
                .color(colors::fg_secondary())
                .into_element()
        }))
        .into_element()
}

fn mutation_err_text<M>(mutation: &UseMutation<M>) -> Option<String>
where
    M: MutationCapability,
    M::Err: std::fmt::Display,
{
    match &*mutation.read().state() {
        MutationStateData::Settled { res: Err(err), .. } => Some(err.to_string()),
        MutationStateData::Loading {
            res: Some(Err(err)),
        } => Some(err.to_string()),
        _ => None,
    }
}

fn offline_dialog(
    username: State<String>,
    uuid_preview: Option<String>,
    error: Option<String>,
    check_pending: bool,
    check_status: Option<(bool, String)>,
    on_check_username: impl FnMut(Event<PressEventData>) + 'static,
    on_confirm: impl FnMut(Event<PressEventData>) + 'static,
    mut show_offline: State<bool>,
) -> impl IntoElement {
    let can_check = !check_pending && !username.read().trim().is_empty();
    OverlayPopup::new()
        .on_close(move |()| show_offline.set(false))
        .child(
            rect()
                .width(Size::window_percent(100.))
                .height(Size::window_percent(100.))
                .center()
                .child(
                    rect()
                        .vertical()
                        .width(Size::px(400.))
                        .max_width(Size::window_percent(90.))
                        .spacing(16.)
                        .padding(Gaps::new_all(20.))
                        .corner_radius(rounded(16.))
                        .background(colors::page_elevated())
                        .border(border_all_color(1., colors::component_border()))
                        .child(
                            label()
                                .text(t("oneclient.settings.accounts.offline.title"))
                                .font_size(text_size(18.))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .color(colors::fg_primary()),
                        )
                        .child(
                            rect()
                                .vertical()
                                .width(Size::fill())
                                .spacing(6.)
                                .child(field_label(t(
                                    "oneclient.settings.accounts.offline.username",
                                )))
                                .child(
                                    rect()
                                        .horizontal()
                                        .width(Size::fill())
                                        .cross_align(Alignment::Center)
                                        .spacing(8.)
                                        .child(
                                            rect().width(Size::flex(1.0)).child(
                                                TextInput::new(username).placeholder(t(
                                                    "oneclient.settings.accounts.offline.username_placeholder",
                                                )),
                                            ),
                                        )
                                        .child(
                                            Button::new()
                                                .secondary()
                                                .enabled(can_check)
                                                .on_press(on_check_username)
                                                .text(if check_pending {
                                                    "Checking..."
                                                } else {
                                                    "Check"
                                                }),
                                        ),
                                ),
                        )
                        .map(check_status, |el, (available, msg)| {
                            el.child(hint_line(
                                if available {
                                    IconType::CheckCircle
                                } else {
                                    IconType::InfoCircle
                                },
                                msg,
                                if available {
                                    colors::brand()
                                } else {
                                    colors::fg_secondary()
                                },
                            ))
                        })
                        .child(
                            rect()
                                .vertical()
                                .width(Size::fill())
                                .spacing(6.)
                                .child(field_label("UUID"))
                                .child(
                                    label()
                                        .text(uuid_preview.unwrap_or_else(|| "-".to_string()))
                                        .font_size(text_size(12.))
                                        .color(colors::fg_secondary()),
                                ),
                        )
                        .map(error, |el, msg| {
                            el.child(hint_line(IconType::AlertTriangle, msg, colors::danger()))
                        })
                        .child(
                            rect()
                                .horizontal()
                                .width(Size::fill())
                                .main_align(Alignment::End)
                                .spacing(8.)
                                .child(
                                    Button::new()
                                        .ghost()
                                        .on_press(move |_| show_offline.set(false))
                                        .text(t("oneclient.common.cancel")),
                                )
                                .child(
                                    Button::new()
                                        .primary()
                                        .on_press(on_confirm)
                                        .child(Icon::new(IconType::Plus).size(16.))
                                        .text(t("oneclient.settings.accounts.offline.confirm")),
                                ),
                        ),
                ),
        )
        .into_element()
}

fn field_label(text: &str) -> impl IntoElement {
    label()
        .text(text.to_string())
        .font_size(text_size(11.))
        .font_weight(FontWeight::MEDIUM)
        .color(colors::fg_secondary())
        .into_element()
}

/// Sits in whatever is left of the hero beside the model so the text must wrap
fn hint_line(icon: IconType, text: String, color: Color) -> impl IntoElement {
    rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(6.)
        .child(Icon::new(icon).size(13.).color(color))
        .child(
            label()
                .text(text)
                .font_size(text_size(12.))
                .width(Size::flex(1.0))
                .color(color),
        )
        .into_element()
}

const REFRESH_SPIN_TIME: u64 = 800;

const REFRESHING_OPACITY: f32 = 0.7;

/// Only the identity half fades the sign-in and remove buttons stay crisp
const SIGNED_OUT_OPACITY: f32 = 0.45;

struct AccountRow {
    id: Uuid,
    username: String,
    kind: AccountKind,
    expires: DateTime<Utc>,
    signed_out: bool,
    is_default: bool,
    set_default: crate::hooks::UseSetDefaultAccount,
    remove: crate::hooks::UseRemoveAccount,
    refresh: crate::hooks::UseRefreshAccount,
    sign_in: MicrosoftLogin,
}

impl PartialEq for AccountRow {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.username == other.username
            && self.kind == other.kind
            && self.expires == other.expires
            && self.signed_out == other.signed_out
            && self.is_default == other.is_default
            && self.sign_in.pending == other.sign_in.pending
    }
}

impl Component for AccountRow {
    fn render_key(&self) -> DiffKey {
        DiffKey::from(&self.id)
    }

    fn render(&self) -> impl IntoElement {
        let id = self.id;
        let is_default = self.is_default;
        let set_default = self.set_default;
        let remove = self.remove;
        let refresh = self.refresh;

        let is_microsoft = self.kind == AccountKind::Microsoft;
        let signed_out = is_microsoft && self.signed_out;
        // A signed-out entry has no token left to call expired
        let expired = is_microsoft && !signed_out && self.expires <= Utc::now();
        let identity_opacity = if signed_out { SIGNED_OUT_OPACITY } else { 1. };
        let sign_in = self.sign_in.clone();

        let mut refreshing = use_state(|| false);
        let is_refreshing = *refreshing.read();

        let spin = use_animation(|conf| {
            conf.on_finish(OnFinish::restart());
            AnimNum::new(0., 360.)
                .time(REFRESH_SPIN_TIME)
                .function(Function::Linear)
        });

        use_side_effect_with_deps(&is_refreshing, move |&is_refreshing| {
            let mut spin = spin;
            if is_refreshing {
                spin.start();
            } else {
                spin.reset();
            }
        });

        let rotation = if is_refreshing {
            spin.get().value()
        } else {
            0.
        };

        let border_color = if signed_out {
            colors::component_border()
        } else if expired {
            colors::danger()
        } else if is_default {
            colors::brand()
        } else {
            colors::component_border()
        };

        rect()
            .horizontal()
            .width(Size::fill())
            .cross_align(Alignment::Center)
            .content(Content::Flex)
            .spacing(12.)
            .padding(Gaps::new_all(12.))
            .corner_radius(rounded(12.))
            .background(colors::page_elevated())
            .border(border_all_color(1., border_color))
            .opacity(if is_refreshing {
                REFRESHING_OPACITY
            } else {
                1.
            })
            .a11y_role(AccessibilityRole::Button)
            .maybe(!is_default && !signed_out, |el| {
                el.cursor(CursorIcon::Pointer)
                    .on_press(move |_| set_default.mutate(SetDefaultAccountKeys { id: Some(id) }))
            })
            .child(
                rect().opacity(identity_opacity).child(
                    Avatar::new(id.to_string())
                        .width(Size::px(AVATAR_SIZE_PX))
                        .height(Size::px(AVATAR_SIZE_PX)),
                ),
            )
            .child(
                rect()
                    .vertical()
                    .width(Size::flex(1.0))
                    .spacing(4.)
                    .opacity(identity_opacity)
                    .child(
                        rect()
                            .horizontal()
                            .cross_align(Alignment::Center)
                            .spacing(6.)
                            .child(
                                label()
                                    .text(self.username.clone())
                                    .font_size(text_size(15.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .max_lines(1)
                                    .color(colors::fg_primary()),
                            )
                            .maybe_child(is_default.then(default_badge))
                            .maybe_child(expired.then(expired_badge))
                            .maybe_child(signed_out.then(signed_out_badge)),
                    )
                    // The kind rides with the id a third badge and a full uuid do not both fit
                    .child(
                        label()
                            .text(if signed_out {
                                t("oneclient.settings.accounts.session_expired").to_string()
                            } else {
                                format!("{} · {id}", kind_label(self.kind))
                            })
                            .font_size(text_size(11.))
                            .max_lines(1)
                            .color(colors::fg_secondary()),
                    ),
            )
            .maybe_child(signed_out.then(|| {
                let pending = sign_in.pending;
                Button::new()
                    .secondary()
                    .enabled(!pending)
                    .tooltip(t("oneclient.settings.accounts.sign_in_again"))
                    .on_press(move |e: Event<PressEventData>| {
                        e.stop_propagation();
                        sign_in.start();
                    })
                    .child(Icon::new(IconType::Globe01).size(16.))
                    .text(if pending {
                        t("oneclient.settings.accounts.signing_in")
                    } else {
                        t("oneclient.settings.accounts.sign_in")
                    })
                    .into_element()
            }))
            .maybe_child((is_microsoft && !signed_out).then(|| {
                Button::new()
                    .ghost()
                    .icon()
                    .tooltip(t("oneclient.settings.accounts.refresh"))
                    .on_press(move |e: Event<PressEventData>| {
                        e.stop_propagation();
                        if *refreshing.peek() {
                            return;
                        }
                        refreshing.set(true);
                        spawn(async move {
                            refresh.mutate_async(RefreshAccountKeys { id }).await;
                            refreshing.set(false);
                        });
                    })
                    .child(
                        rect().rotate(rotation).child(
                            Icon::new(IconType::RefreshCw01)
                                .size(18.)
                                .color(if expired {
                                    colors::danger()
                                } else {
                                    colors::fg_secondary()
                                }),
                        ),
                    )
                    .into_element()
            }))
            .child(
                Button::new()
                    .ghost()
                    .icon()
                    .enabled(false)
                    .tooltip(t("oneclient.common.edit"))
                    .child(
                        Icon::new(IconType::Pencil01)
                            .size(18.)
                            .color(colors::fg_secondary()),
                    ),
            )
            .child(
                Button::new()
                    .ghost()
                    .icon()
                    .tooltip(t("oneclient.settings.accounts.remove"))
                    .on_press(move |e: Event<PressEventData>| {
                        e.stop_propagation();
                        remove.mutate(RemoveAccountKeys { id });
                    })
                    .child(
                        Icon::new(IconType::Trash01)
                            .size(18.)
                            .color(colors::fg_secondary()),
                    ),
            )
            .into_element()
    }
}

fn kind_label(kind: AccountKind) -> &'static str {
    match kind {
        AccountKind::Microsoft => "Microsoft",
        AccountKind::Offline => t("oneclient.settings.accounts.kind.offline"),
    }
}

fn default_badge() -> impl IntoElement {
    badge(
        Icon::new(IconType::CheckCircle)
            .size(12.)
            .color(colors::brand())
            .into_element(),
        t("oneclient.common.default").to_string(),
        colors::brand(),
        colors::brand(),
    )
}

fn expired_badge() -> impl IntoElement {
    badge(
        Icon::new(IconType::AlertTriangle)
            .size(12.)
            .color(colors::danger())
            .into_element(),
        t("oneclient.settings.accounts.badge.expired").to_string(),
        colors::danger(),
        colors::danger(),
    )
}

fn signed_out_badge() -> impl IntoElement {
    badge(
        Icon::new(IconType::AlertTriangle)
            .size(12.)
            .color(colors::fg_secondary())
            .into_element(),
        t("oneclient.settings.accounts.badge.signed_out").to_string(),
        colors::component_border(),
        colors::fg_secondary(),
    )
}

fn badge(icon: impl IntoElement, text: String, border: Color, fg: Color) -> impl IntoElement {
    rect()
        .horizontal()
        .cross_align(Alignment::Center)
        .spacing(4.)
        .padding(Gaps::new_symmetric(2., 8.))
        .corner_radius(rounded(999.))
        .border(border_all_color(1., border))
        .background(colors::component_bg())
        .child(icon)
        .child(
            label()
                .text(text)
                .font_size(text_size(10.))
                .font_weight(FontWeight::MEDIUM)
                .color(fg),
        )
        .into_element()
}

fn empty_state() -> Element {
    rect()
        .vertical()
        .width(Size::fill())
        .center()
        .padding(Gaps::new_all(32.))
        .spacing(8.)
        .corner_radius(rounded(12.))
        .background(colors::page_elevated())
        .child(
            Icon::new(IconType::Users01)
                .size(32.)
                .color(colors::fg_secondary()),
        )
        .child(
            label()
                .text(t("oneclient.settings.accounts.empty"))
                .font_size(text_size(14.))
                .color(colors::fg_secondary()),
        )
        .into_element()
}

inventory::submit! {
    SearchItem {
        id: "nav.accounts",
        icon: IconType::Users01,
        title: "oneclient.layout.settings.tab.accounts",
        description: "oneclient.layout.search.nav.accounts.description",
        keywords: &["account", "login", "microsoft", "msa"],
        route: Route::SettingsAccounts {},
    }
}

async fn fetch_official_skin(username: &str) -> Result<LoadedSkinPreview, String> {
    let state = crate::launcher::state().map_err(|err| err.to_string())?;
    let requester = &state.services.requester;
    let http = requester.http();

    let Some((uuid, canonical_name)) =
        oneclient_auth::lookup_online_profile(http, username).await?
    else {
        return Err(format!("No official Minecraft account uses \"{username}\"."));
    };

    let profile = oneclient_mc::fetch_player_profile_view(
        requester,
        &uuid.simple().to_string(),
        None,
    )
    .await
    .map_err(|err| format!("Couldn't load profile for {canonical_name}: {err}"))?;

    let skin = match profile.skin_url {
        Some(url) => {
            let bytes = http
                .get(&url)
                .send()
                .await
                .map_err(|err| format!("Couldn't download skin: {err}"))?
                .error_for_status()
                .map_err(|err| format!("Couldn't download skin: {err}"))?
                .bytes()
                .await
                .map_err(|err| format!("Couldn't read skin: {err}"))?;
            Some((bytes, profile.is_slim))
        }
        None => None,
    };

    let cape = match profile.cape_url {
        Some(url) => {
            let bytes = http
                .get(&url)
                .send()
                .await
                .map_err(|err| format!("Couldn't download cape: {err}"))?
                .error_for_status()
                .map_err(|err| format!("Couldn't download cape: {err}"))?
                .bytes()
                .await
                .map_err(|err| format!("Couldn't read cape: {err}"))?;
            Some(bytes)
        }
        None => None,
    };

    Ok(LoadedSkinPreview {
        username: canonical_name,
        skin,
        cape,
    })
}
