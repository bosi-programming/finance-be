create table app_states (
    user_id bigint primary key references users (id) on delete cascade,
    state jsonb not null,
    updated_at timestamptz not null default now()
);
