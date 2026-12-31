from pydantic import BaseModel, EmailStr, Field


class LoginRequest(BaseModel):
    email: EmailStr
    password: str


class RegisterRequest(BaseModel):
    first_name: str = Field(min_length=1, max_length=80)
    last_name: str = Field(min_length=1, max_length=100)
    email: EmailStr
    password: str = Field(min_length=8, max_length=128)


class LoginResponse(BaseModel):
    authenticated: bool
    email: str
    name: str
    role: str
    message: str


class PasswordResetRequest(BaseModel):
    email: EmailStr


class PasswordResetCodeRequest(BaseModel):
    email: EmailStr
    code: str = Field(min_length=8, max_length=8)


class PasswordResetCodeResponse(BaseModel):
    verified: bool
    reset_token: str
    message: str


class PasswordResetConfirmRequest(BaseModel):
    email: EmailStr
    reset_token: str = Field(min_length=32, max_length=128)
    password: str = Field(min_length=8, max_length=128)
