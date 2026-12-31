use yew::prelude::*;
use web_sys::{HtmlInputElement, InputEvent, KeyboardEvent, SubmitEvent};
use wasm_bindgen_futures::spawn_local;
use crate::{api, models::LoginResponse};

#[derive(Properties, PartialEq)]
pub struct LoginProps {
    pub on_login: Callback<LoginResponse>,
}

fn show_password_updated_alert() {
    let _ = js_sys::eval(r#"
        Swal.fire({
            icon: 'success',
            title: '¡Contraseña actualizada!',
            text: 'Tu nueva contraseña se ha creado correctamente. Ya puedes iniciar sesión en TEINOR.',
            footer: '<strong>Operación exitosa</strong>',
            confirmButtonText: 'Ir al Login',
            confirmButtonColor: '#172b3a',
            timer: 2000,
            timerProgressBar: true,
            allowOutsideClick: false,
            allowEscapeKey: false
        }).then(() => {
            window.location.href = window.location.pathname;
        });
    "#);
}

#[function_component(LoginPage)]
pub fn login_page(props: &LoginProps) -> Html {
    let register_mode = use_state(|| false);
    let first = use_state(String::new);
    let last = use_state(String::new);
    let email = use_state(String::new);
    let password = use_state(String::new);
    let confirm = use_state(String::new);
    let error = use_state(String::new);
    let loading = use_state(|| false);
    let show_password = use_state(|| false);
    let show_confirm_password = use_state(|| false);

    let forgot_mode = use_state(|| false);
    let forgot_step = use_state(|| 0u8); // 0 correo, 1 código, 2 nueva contraseña
    let reset_code = use_state(|| vec![String::new(); 8]);
    let reset_token = use_state(String::new);
    let reset_password = use_state(String::new);
    let reset_confirm = use_state(String::new);

    let input_text = |state: UseStateHandle<String>| Callback::from(move |e: InputEvent| {
        let el: HtmlInputElement = e.target_unchecked_into();
        state.set(el.value());
    });

    let on_submit = {
        let register_mode=register_mode.clone(); let first=first.clone(); let last=last.clone();
        let email=email.clone(); let password=password.clone(); let confirm=confirm.clone();
        let error=error.clone(); let loading=loading.clone(); let on_login=props.on_login.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            let em=email.trim().to_string(); let pw=(*password).clone();
            if em.is_empty() || pw.is_empty() {
                error.set("Completa tu correo electrónico y contraseña.".into()); return;
            }
            let is_reg=*register_mode;
            let f=first.trim().to_string(); let l=last.trim().to_string();
            if is_reg {
                if f.is_empty() || l.is_empty() { error.set("Completa tus nombres y apellidos.".into()); return; }
                if pw.len()<8 { error.set("La contraseña debe tener al menos 8 caracteres.".into()); return; }
                if pw != *confirm { error.set("Las contraseñas no coinciden.".into()); return; }
            }
            error.set(String::new()); loading.set(true);
            let error2=error.clone(); let loading2=loading.clone(); let callback=on_login.clone();
            spawn_local(async move {
                let result=if is_reg { api::register_user(&f,&l,&em,&pw).await }
                    else { api::login(&em,&pw).await };
                loading2.set(false);
                match result { Ok(user)=>callback.emit(user), Err(msg)=>error2.set(msg) }
            });
        })
    };

    let toggle = { let show=show_password.clone(); Callback::from(move |_| show.set(!*show)) };
    let toggle_confirm = { let show=show_confirm_password.clone(); Callback::from(move |_| show.set(!*show)) };

    let send_reset_code = {
        let email=email.clone(); let error=error.clone(); let loading=loading.clone();
        let forgot_step=forgot_step.clone();
        Callback::from(move |_| {
            let em=email.trim().to_string();
            if em.is_empty() || !em.contains('@') {
                error.set("Escribe un correo electrónico válido.".into()); return;
            }
            error.set(String::new()); loading.set(true);
            let error2=error.clone(); let loading2=loading.clone(); let step=forgot_step.clone();
            spawn_local(async move {
                match api::request_password_reset(&em).await {
                    Ok(result) if result.sent => { step.set(1); error2.set(String::new()); }
                    Ok(result) => error2.set(result.message),
                    Err(msg) => error2.set(msg),
                }
                loading2.set(false);
            });
        })
    };

    let verify_code = {
        let email=email.clone(); let code_state=reset_code.clone(); let error=error.clone();
        let loading=loading.clone(); let step=forgot_step.clone(); let token=reset_token.clone();
        Callback::from(move |_| {
            let code=code_state.iter().map(|s| s.as_str()).collect::<String>();
            if code.len()!=8 { error.set("Completa los 8 caracteres del código.".into()); return; }
            error.set(String::new()); loading.set(true);
            let em=email.trim().to_string(); let error2=error.clone(); let loading2=loading.clone();
            let step2=step.clone(); let token2=token.clone();
            spawn_local(async move {
                match api::verify_password_reset_code(&em, &code).await {
                    Ok(result) => { token2.set(result.reset_token); step2.set(2); error2.set(String::new()); }
                    Err(msg) => error2.set(msg),
                }
                loading2.set(false);
            });
        })
    };

    let save_new_password = {
        let email=email.clone(); let token=reset_token.clone(); let pw=reset_password.clone();
        let confirm=reset_confirm.clone(); let error=error.clone(); let loading=loading.clone();
        let forgot_step=forgot_step.clone();
        Callback::from(move |_| {
            let p=(*pw).clone(); let c=(*confirm).clone();
            if p.len()<8 { error.set("La contraseña debe tener al menos 8 caracteres.".into()); return; }
            if p != c { error.set("Las contraseñas no coinciden.".into()); return; }
            error.set(String::new()); loading.set(true);
            let em=email.trim().to_string(); let rt=(*token).clone();
            let error2=error.clone(); let loading2=loading.clone(); let step=forgot_step.clone();
            spawn_local(async move {
                match api::confirm_password_reset(&em, &rt, &p).await {
                    Ok(_) => {
                        loading2.set(false);
                        step.set(0);
                        show_password_updated_alert();
                    }
                    Err(msg) => { loading2.set(false); error2.set(msg); }
                }
            });
        })
    };

    let reset_code_refs: Vec<NodeRef> = (0..8).map(|_| NodeRef::default()).collect();

    let reset_code_inputs = (0..8).map(|index| {
        let code_state=reset_code.clone();
        let refs=reset_code_refs.clone();
        let oninput=Callback::from(move |e: InputEvent| {
            let el: HtmlInputElement=e.target_unchecked_into();
            let mut value=el.value().to_uppercase();
            value.retain(|c| c.is_ascii_alphanumeric());
            let ch=value.chars().next().map(|c| c.to_string()).unwrap_or_default();
            let mut next=(*code_state).clone();
            next[index]=ch;
            code_state.set(next);
            if !value.is_empty() && index<7 {
                if let Some(input)=refs[index+1].cast::<HtmlInputElement>() { let _=input.focus(); }
            }
        });
        let code_state=reset_code.clone();
        let refs=reset_code_refs.clone();
        let onkeydown=Callback::from(move |e: KeyboardEvent| {
            if e.key()=="Backspace" && code_state[index].is_empty() && index>0 {
                if let Some(input)=refs[index-1].cast::<HtmlInputElement>() { let _=input.focus(); }
            }
        });
        html! {
            <input
                ref={reset_code_refs[index].clone()}
                class="auth-code-box"
                type="text"
                maxlength="1"
                inputmode="text"
                autocomplete="one-time-code"
                value={(*reset_code)[index].clone()}
                oninput={oninput}
                onkeydown={onkeydown}
                aria-label={format!("Carácter {}", index+1)}
            />
        }
    }).collect::<Html>();

    let reset_code_complete = reset_code.iter().all(|c| c.len()==1);

    let back_to_login = {
        let forgot_step=forgot_step.clone(); let forgot_mode=forgot_mode.clone(); let error=error.clone();
        Callback::from(move |_| { forgot_step.set(0); forgot_mode.set(false); error.set(String::new()); })
    };

    html! {
        <main class="auth-screen">
            <section class="auth-layout">
                <aside class="auth-showcase">
                    <div class="auth-brand"><div class="auth-brand-mark">{"T"}</div><div>
                        <div class="auth-brand-name">{"TEINOR"}</div><div class="auth-brand-caption">{"DATA WORKSPACE"}</div>
                    </div></div>
                    <div class="auth-showcase-content">
                        <div class="auth-eyebrow"><span class="auth-eyebrow-dot"></span>{"PLATAFORMA DE DATOS"}</div>
                        <h1>{"Información"}<br/>{"clara y bajo control."}</h1>
                        <p class="auth-showcase-description">{"Un solo entorno para gestionar fuentes, consultar actividad y supervisar tus procesos de datos."}</p>
                        <div class="auth-feature-list">
                            <div class="auth-feature"><span class="auth-feature-icon">{"↗"}</span><div><strong>{"Ingesta inteligente"}</strong><span>{"Conecta y organiza tus fuentes de datos."}</span></div></div>
                            <div class="auth-feature"><span class="auth-feature-icon">{"◷"}</span><div><strong>{"Monitoreo en tiempo real"}</strong><span>{"Mantén tus procesos siempre visibles."}</span></div></div>
                            <div class="auth-feature"><span class="auth-feature-icon">{"◇"}</span><div><strong>{"Gobierno y seguridad"}</strong><span>{"Gestiona el acceso desde un solo espacio."}</span></div></div>
                        </div>
                    </div>
                    <div class="auth-showcase-footer"><span>{"TEINOR · DATA INGESTION & MONITORING"}</span><span>{"SEGURO · CENTRALIZADO · CONFIABLE"}</span></div>
                    <div class="auth-decoration auth-decoration-one"></div><div class="auth-decoration auth-decoration-two"></div>
                </aside>

                <section class="auth-form-panel">
                    <div class="auth-mobile-brand">
                        <div class="auth-brand-mark">{"T"}</div>
                        <div class="auth-mobile-brand-copy">
                            <span class="auth-mobile-brand-name">{"TEINOR"}</span>
                            <span class="auth-mobile-brand-caption">{"DATA WORKSPACE"}</span>
                        </div>
                    </div>
                    <div class="auth-form-wrap">
                        <div class="auth-form-heading">
                            <h2>
                                {if *forgot_mode {"Restablecer contraseña"} else if *register_mode {"Crear una cuenta"} else {"Iniciar sesión"}}
                            </h2>
                            <p>
                                {if *forgot_mode && *forgot_step == 1 {"Escribe el código de 8 caracteres que enviamos a tu correo electrónico."}
                                 else if *forgot_mode && *forgot_step == 2 {"Crea una nueva contraseña para tu cuenta."}
                                 else if *forgot_mode {"Escribe el correo electrónico asociado a tu cuenta."}
                                 else if *register_mode {"Registra tus datos para crear tu usuario."}
                                 else {"Introduce tus credenciales para acceder al entorno de trabajo."}}
                            </p>
                        </div>

                        {if !*forgot_mode && !*register_mode {
                            html! {
                                <form class="auth-form" onsubmit={on_submit}>
                                    <div class="auth-field"><label for="email">{"Correo electrónico"}</label><div class="auth-input-wrap"><span class="auth-input-icon">{"@"}</span><input id="email" type="email" placeholder="nombre@empresa.com" value={(*email).clone()} oninput={input_text(email.clone())} autocomplete="username" required=true /></div></div>
                                    <div class="auth-field"><label for="password">{"Contraseña"}</label><div class="auth-input-wrap"><span class="auth-input-icon">{"●"}</span><input id="password" type={if *show_password {"text"} else {"password"}} placeholder="Escribe tu contraseña" value={(*password).clone()} oninput={input_text(password.clone())} autocomplete="current-password" required=true /><button class="auth-password-toggle" type="button" onclick={toggle.clone()}>{if *show_password {"Ocultar"} else {"Mostrar"}}</button></div></div>
                                    {if !error.is_empty(){html!{<div class="auth-error" role="alert"><span>{"!"}</span><p>{(*error).clone()}</p></div>}}else{html!{}}}
                                    <button class="auth-submit" type="submit" disabled={*loading}>{if *loading {"Procesando..."} else {"Entrar a TEINOR →"}}</button>
                                    <div class="auth-extra-actions">
                                        <button class="auth-extra-button auth-register-button" type="button" onclick={{
                                            let mode=register_mode.clone(); let err=error.clone();
                                            Callback::from(move |_| {mode.set(true);err.set(String::new());})
                                        }}>{"Registrarse"}</button>
                                        <button class="auth-login-link auth-forgot-link" type="button" onclick={{
                                            let forgot=forgot_step.clone(); let forgot_mode=forgot_mode.clone(); let err=error.clone();
                                            Callback::from(move |_| {forgot.set(0); forgot_mode.set(true); err.set(String::new());})
                                        }}>{"¿Olvidaste tu contraseña?"}</button>
                                    </div>
                                    <button class="auth-extra-button auth-back-button" type="button" onclick={Callback::from({
                                        let forgot=forgot_step.clone(); let err=error.clone();
                                        move |_| { forgot.set(0); err.set(String::new()); }
                                    })} style="display:none">{"Volver"}</button>
                                </form>
                            }
                        } else if !*forgot_mode && *register_mode {
                            html! {
                                <form class="auth-form" onsubmit={on_submit}>
                                    <div class="auth-field"><label for="reg-nombres">{"Nombre(s)"}</label><div class="auth-input-wrap"><span class="auth-input-icon">{"◇"}</span><input id="reg-nombres" type="text" placeholder="Ingresa tus nombres" value={(*first).clone()} oninput={input_text(first.clone())} required=true /></div></div>
                                    <div class="auth-field"><label for="reg-apellidos">{"Apellido(s)"}</label><div class="auth-input-wrap"><span class="auth-input-icon">{"◇"}</span><input id="reg-apellidos" type="text" placeholder="Ingresa tus apellidos" value={(*last).clone()} oninput={input_text(last.clone())} required=true /></div></div>
                                    <div class="auth-field"><label for="email">{"Correo electrónico"}</label><div class="auth-input-wrap"><span class="auth-input-icon">{"@"}</span><input id="email" type="email" placeholder="nombre@empresa.com" value={(*email).clone()} oninput={input_text(email.clone())} required=true /></div></div>
                                    <div class="auth-field"><label for="password">{"Contraseña"}</label><div class="auth-input-wrap"><span class="auth-input-icon">{"●"}</span><input id="password" type={if *show_password {"text"} else {"password"}} placeholder="Escribe tu contraseña" value={(*password).clone()} oninput={input_text(password.clone())} required=true /><button class="auth-password-toggle" type="button" onclick={toggle.clone()}>{if *show_password {"Ocultar"} else {"Mostrar"}}</button></div></div>
                                    <div class="auth-field"><label for="reg-confirm">{"Confirmar contraseña"}</label><div class="auth-input-wrap"><span class="auth-input-icon">{"●"}</span><input id="reg-confirm" type={if *show_confirm_password {"text"} else {"password"}} placeholder="Repite tu contraseña" value={(*confirm).clone()} oninput={input_text(confirm.clone())} required=true /><button class="auth-password-toggle" type="button" onclick={toggle_confirm.clone()}>{if *show_confirm_password {"Ocultar"} else {"Mostrar"}}</button></div></div>
                                    {if !error.is_empty(){html!{<div class="auth-error" role="alert"><span>{"!"}</span><p>{(*error).clone()}</p></div>}}else{html!{}}}
                                    <button class="auth-submit" type="submit" disabled={*loading}>{if *loading {"Procesando..."} else {"Crear cuenta"}}</button>
                                    <div class="auth-register-return"><span>{"¿Ya tienes una cuenta?"}</span><button class="auth-login-link" type="button" onclick={{
                                        let mode=register_mode.clone(); let err=error.clone();
                                        Callback::from(move |_| {mode.set(false);err.set(String::new());})
                                    }}>{"Iniciar sesión"}</button></div>
                                </form>
                            }
                        } else if *forgot_mode && *forgot_step == 0 {
                            html! {
                                <form class="auth-form" onsubmit={Callback::from({
                                    let send=send_reset_code.clone();
                                    move |e: SubmitEvent| { e.prevent_default(); send.emit(()); }
                                })}>
                                    <div class="auth-field"><label for="forgot-email">{"Correo electrónico"}</label><div class="auth-input-wrap"><span class="auth-input-icon">{"@"}</span><input id="forgot-email" type="email" placeholder="nombre@empresa.com" value={(*email).clone()} oninput={input_text(email.clone())} autocomplete="email" required=true /></div></div>
                                    {if !error.is_empty(){html!{<div class="auth-error" role="alert"><span>{"!"}</span><p>{(*error).clone()}</p></div>}}else{html!{}}}
                                    <button class="auth-submit" type="submit" disabled={*loading}>{if *loading {"Enviando código..."} else {"Enviar codigo de restablecimiento"}}</button>
                                    <button class="auth-extra-button auth-back-button" type="button" onclick={back_to_login.clone()}>{"← Volver al inicio de sesión"}</button>
                                </form>
                            }
                        } else if *forgot_step == 1 {
                            html! {
                                <div class="auth-form">
                                    <div class="auth-code-help">{"Revisa tu correo. El código tiene 8 caracteres y vence después de 2 minutos."}</div>
                                    <div class="auth-code-grid">{reset_code_inputs}</div>
                                    {if !error.is_empty(){html!{<div class="auth-error" role="alert"><span>{"!"}</span><p>{(*error).clone()}</p></div>}}else{html!{}}}
                                    <button class="auth-submit" type="button" disabled={!reset_code_complete || *loading} onclick={verify_code.clone()}>{if *loading {"Verificando..."} else {"Continuar"}}</button>
                                    <button class="auth-extra-button auth-back-button" type="button" onclick={{
                                        let send=send_reset_code.clone(); Callback::from(move |_| send.emit(()))
                                    }}>{"Reenviar código"}</button>
                                    <button class="auth-extra-button auth-back-button" type="button" onclick={back_to_login.clone()}>{"← Volver al inicio de sesión"}</button>
                                </div>
                            }
                        } else {
                            html! {
                                <div class="auth-form">
                                    <div class="auth-field"><label for="new-password">{"Nueva contraseña"}</label><div class="auth-input-wrap"><span class="auth-input-icon">{"●"}</span><input id="new-password" type="password" placeholder="Escribe tu nueva contraseña" value={(*reset_password).clone()} oninput={input_text(reset_password.clone())} autocomplete="new-password" /></div></div>
                                    <div class="auth-field"><label for="confirm-new-password">{"Confirmar contraseña"}</label><div class="auth-input-wrap"><span class="auth-input-icon">{"●"}</span><input id="confirm-new-password" type="password" placeholder="Repite tu nueva contraseña" value={(*reset_confirm).clone()} oninput={input_text(reset_confirm.clone())} autocomplete="new-password" /></div></div>
                                    {if !error.is_empty(){html!{<div class="auth-error" role="alert"><span>{"!"}</span><p>{(*error).clone()}</p></div>}}else{html!{}}}
                                    <button class="auth-submit" type="button" disabled={*loading} onclick={save_new_password}>{if *loading {"Actualizando..."} else {"Cambiar contraseña"}}</button>
                                </div>
                            }
                        }}
                    </div>
                </section>
            </section>
        </main>
    }
}
