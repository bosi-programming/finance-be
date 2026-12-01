create table oauth_clients (
    client_id text primary key,
    redirect_uris text[] not null,
    created_at timestamptz not null default now()
);

create table auth_codes (
    code_hash text primary key,
    client_id text not null references oauth_clients (client_id) on delete cascade,
    user_id bigint not null references users (id) on delete cascade,
    code_challenge text not null,
    redirect_uri text not null,
    expires_at timestamptz not null
);

create table access_tokens (
    token_hash text primary key,
    client_id text not null references oauth_clients (client_id) on delete cascade,
    user_id bigint not null references users (id) on delete cascade,
    expires_at timestamptz not null
);

create index access_tokens_user_id on access_tokens (user_id);
