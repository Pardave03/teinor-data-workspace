import hashlib
import hmac
import os
import secrets
import smtplib
from datetime import datetime, timedelta, timezone
from email.message import EmailMessage

from fastapi import APIRouter, HTTPException  # type: ignore

from app.database import get_connection
from app.models.auth import (
    LoginRequest, LoginResponse, RegisterRequest,
    PasswordResetRequest, PasswordResetCodeRequest, PasswordResetCodeResponse,
    PasswordResetConfirmRequest,
)

router = APIRouter(prefix="/api/auth", tags=["auth"])
RESET_CODE_TTL_MINUTES = 2
RESET_TOKEN_TTL_MINUTES = 10


def _hash_password(password: str, salt: bytes | None = None) -> tuple[str, str]:
    salt = salt or secrets.token_bytes(16)
    digest = hashlib.pbkdf2_hmac("sha256", password.encode("utf-8"), salt, 310_000)
    return salt.hex(), digest.hex()


def _verify_password(password: str, salt_hex: str, expected_hex: str) -> bool:
    _, actual = _hash_password(password, bytes.fromhex(salt_hex))
    return hmac.compare_digest(actual, expected_hex)


def _hash_reset_value(value: str) -> str:
    secret = os.getenv("TEINOR_RESET_SECRET", "teinor-local-reset-secret-change-me").encode("utf-8")
    return hmac.new(secret, value.encode("utf-8"), hashlib.sha256).hexdigest()


def _utc_now() -> datetime:
    return datetime.now(timezone.utc)


def _send_reset_email(to_email: str, first_name: str, code: str) -> None:
    host = os.getenv("SMTP_HOST", "").strip()
    port = int(os.getenv("SMTP_PORT", "465"))
    username = os.getenv("SMTP_USER", "").strip()
    password = os.getenv("SMTP_PASSWORD", "")
    sender = os.getenv("SMTP_FROM", username).strip()

    if not host or not username or not password or not sender:
        raise RuntimeError(
            "El correo no está configurado. Define SMTP_HOST, SMTP_PORT, SMTP_USER, "
            "SMTP_PASSWORD y SMTP_FROM en las variables de entorno del backend."
        )

    msg = EmailMessage()
    msg["Subject"] = "TEINOR — Código de restablecimiento de contraseña"
    msg["From"] = sender
    msg["To"] = to_email
    msg.set_content(
        f"""Hola {first_name},

Recibimos una solicitud para restablecer tu contraseña de TEINOR.

Tu código de restablecimiento es:

{code}

Este código es alfanumérico, tiene 8 caracteres y vence en 2 minutos.

Si no solicitaste este cambio, puedes ignorar este correo.

TEINOR · DATA WORKSPACE
"""
    )
    msg.add_alternative(
        f"""<!doctype html>
<html lang="es"><body style="margin:0;padding:24px;background:#f4f6f8;font-family:Arial,sans-serif;color:#172b3a">
<div style="max-width:560px;margin:auto;background:#fff;border:1px solid #dce2e7;border-radius:10px;padding:30px">
<div style="font-size:20px;font-weight:800;letter-spacing:4px">TEINOR</div>
<p>Hola {first_name},</p><p>Recibimos una solicitud para restablecer tu contraseña.</p>
<div style="margin:28px 0;padding:20px;text-align:center;background:#f5f7f9;border:1px solid #e1e6ea;border-radius:8px">
<div style="font-size:11px;color:#6d7982;letter-spacing:1px">CÓDIGO DE RESTABLECIMIENTO</div>
<div style="margin-top:10px;font-size:30px;font-weight:800;letter-spacing:8px;color:#172b3a">{code}</div>
</div>
<p style="font-size:13px;color:#66737c">Este código es válido durante <strong>2 minutos</strong>.</p>
<p style="font-size:12px;color:#8a949a">Si no solicitaste este cambio, puedes ignorar este correo.</p>
<hr style="border:0;border-top:1px solid #e8ebed;margin:24px 0">
<div style="font-size:10px;color:#8a949a;letter-spacing:1px">TEINOR · DATA WORKSPACE</div>
</div></body></html>""",
        subtype="html",
    )

    if port == 465:
        with smtplib.SMTP_SSL(host, port, timeout=20) as smtp:
            smtp.login(username, password)
            smtp.send_message(msg)
    else:
        with smtplib.SMTP(host, port, timeout=20) as smtp:
            smtp.ehlo()
            smtp.starttls()
            smtp.ehlo()
            smtp.login(username, password)
            smtp.send_message(msg)


@router.post("/register", response_model=LoginResponse)
async def register(payload: RegisterRequest):
    first = payload.first_name.strip()
    last = payload.last_name.strip()
    email = str(payload.email).lower().strip()
    role = "ACCOUNTADMIN"
    if not first or not last:
        raise HTTPException(status_code=400, detail="Completa nombres y apellidos.")
    if len(payload.password) < 8:
        raise HTTPException(status_code=400, detail="La contraseña debe tener al menos 8 caracteres.")
    salt, password_hash = _hash_password(payload.password)
    try:
        with get_connection() as conn:
            conn.execute(
                """INSERT INTO users (first_name, last_name, email, password_hash, salt, role)
                   VALUES (?, ?, ?, ?, ?, ?)""",
                (first, last, email, password_hash, salt, role),
            )
    except Exception as exc:
        if "UNIQUE" in str(exc).upper():
            raise HTTPException(status_code=409, detail="Este correo electrónico ya está registrado.")
        raise
    return LoginResponse(authenticated=True, email=email, name=f"{first} {last}", role=role,
                         message="Cuenta creada correctamente.")


@router.post("/login", response_model=LoginResponse)
async def login(payload: LoginRequest):
    email = str(payload.email).lower().strip()
    with get_connection() as conn:
        user = conn.execute(
            "SELECT first_name, last_name, email, password_hash, salt, role FROM users WHERE email = ?",
            (email,),
        ).fetchone()
    if not user or not _verify_password(payload.password, user["salt"], user["password_hash"]):
        raise HTTPException(status_code=401, detail="Correo o contraseña incorrectos.")
    return LoginResponse(authenticated=True, email=user["email"],
                         name=f'{user["first_name"]} {user["last_name"]}', role=user["role"],
                         message="Inicio de sesión correcto.")


@router.post("/password-reset/request")
async def request_password_reset(payload: PasswordResetRequest):
    email = str(payload.email).lower().strip()
    with get_connection() as conn:
        user = conn.execute(
            "SELECT id, first_name, email FROM users WHERE email = ?", (email,)
        ).fetchone()
        if not user:
            return {"sent": False, "message": "No existe una cuenta registrada con ese correo electrónico."}

        code = "".join(secrets.choice("ABCDEFGHJKLMNPQRSTUVWXYZ23456789") for _ in range(8))
        expires_at = (_utc_now() + timedelta(minutes=RESET_CODE_TTL_MINUTES)).isoformat()
        conn.execute("DELETE FROM password_reset_tokens WHERE user_id = ?", (user["id"],))
        conn.execute(
            """INSERT INTO password_reset_tokens (user_id, code_hash, expires_at)
               VALUES (?, ?, ?)""",
            (user["id"], _hash_reset_value(code), expires_at),
        )
        conn.commit()

    try:
        _send_reset_email(user["email"], user["first_name"], code)
    except Exception as exc:
        with get_connection() as conn:
            conn.execute("DELETE FROM password_reset_tokens WHERE user_id = ?", (user["id"],))
            conn.commit()
        raise HTTPException(status_code=503, detail=f"No se pudo enviar el correo de restablecimiento: {exc}")

    return {"sent": True, "message": "Código enviado correctamente. Revisa tu correo electrónico."}


@router.post("/password-reset/verify", response_model=PasswordResetCodeResponse)
async def verify_password_reset_code(payload: PasswordResetCodeRequest):
    email = str(payload.email).lower().strip()
    code = payload.code.strip().upper()
    with get_connection() as conn:
        row = conn.execute(
            """SELECT t.id, t.code_hash, t.expires_at, t.attempts, t.verified_at
               FROM password_reset_tokens t JOIN users u ON u.id = t.user_id
               WHERE u.email = ? ORDER BY t.id DESC LIMIT 1""",
            (email,),
        ).fetchone()
        if not row:
            raise HTTPException(status_code=400, detail="El código es incorrecto o ya no es válido.")
        if row["verified_at"]:
            raise HTTPException(status_code=400, detail="El código ya fue utilizado.")
        if _utc_now() >= datetime.fromisoformat(row["expires_at"]):
            conn.execute("DELETE FROM password_reset_tokens WHERE id = ?", (row["id"],))
            conn.commit()
            raise HTTPException(status_code=400, detail="El código ha vencido. Solicita un nuevo código.")
        if row["attempts"] >= 5 or not hmac.compare_digest(_hash_reset_value(code), row["code_hash"]):
            conn.execute("UPDATE password_reset_tokens SET attempts = attempts + 1 WHERE id = ?", (row["id"],))
            conn.commit()
            raise HTTPException(status_code=400, detail="El código es incorrecto.")

        reset_token = secrets.token_urlsafe(48)
        conn.execute(
            """UPDATE password_reset_tokens
               SET verified_at = ?, reset_token_hash = ?, reset_token_expires_at = ?
               WHERE id = ?""",
            (_utc_now().isoformat(), _hash_reset_value(reset_token),
             (_utc_now() + timedelta(minutes=RESET_TOKEN_TTL_MINUTES)).isoformat(), row["id"]),
        )
        conn.commit()
    return PasswordResetCodeResponse(verified=True, reset_token=reset_token, message="Código correcto.")


@router.post("/password-reset/confirm")
async def confirm_password_reset(payload: PasswordResetConfirmRequest):
    email = str(payload.email).lower().strip()
    with get_connection() as conn:
        row = conn.execute(
            """SELECT t.id, t.user_id, t.reset_token_hash, t.reset_token_expires_at
               FROM password_reset_tokens t JOIN users u ON u.id = t.user_id
               WHERE u.email = ? AND t.verified_at IS NOT NULL
               ORDER BY t.id DESC LIMIT 1""",
            (email,),
        ).fetchone()
        if not row or not row["reset_token_hash"]:
            raise HTTPException(status_code=400, detail="La sesión de restablecimiento no es válida.")
        if _utc_now() >= datetime.fromisoformat(row["reset_token_expires_at"]):
            raise HTTPException(status_code=400, detail="La sesión de restablecimiento ha vencido. Solicita un nuevo código.")
        if not hmac.compare_digest(_hash_reset_value(payload.reset_token), row["reset_token_hash"]):
            raise HTTPException(status_code=400, detail="La sesión de restablecimiento no es válida.")

        salt, password_hash = _hash_password(payload.password)
        conn.execute("UPDATE users SET password_hash = ?, salt = ? WHERE id = ?",
                     (password_hash, salt, row["user_id"]))
        conn.execute("DELETE FROM password_reset_tokens WHERE id = ?", (row["id"],))
        conn.commit()
    return {"updated": True, "message": "Contraseña actualizada correctamente."}
