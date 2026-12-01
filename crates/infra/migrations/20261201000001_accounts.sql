create table users (
    id bigint generated always as identity primary key,
    email text not null unique,
    password_hash text not null,
    confirmed_at timestamptz,
    created_at timestamptz not null default now()
);

create table sessions (
    token_hash text primary key,
    user_id bigint not null references users (id) on delete cascade,
    expires_at timestamptz not null
);

create index sessions_user_id on sessions (user_id);

create table email_tokens (
    token_hash text primary key,
    user_id bigint not null references users (id) on delete cascade,
    expires_at timestamptz not null
);

create index email_tokens_user_id on email_tokens (user_id);
