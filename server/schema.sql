-- How many positions each visitor asked about today. `who` is a keyed hash that changes every day (server/index.js).
create table if not exists public.asked (day date not null, who text not null, n integer not null, primary key (day, who));
alter table public.asked enable row level security; -- no policy: only the server's own key gets in
revoke all on public.asked from anon, authenticated;
create or replace function public.spend(who text, more integer) returns integer
language plpgsql security definer set search_path = '' as $$
#variable_conflict use_column
declare total integer;
begin
  if more = 0 or random() < 0.01 then delete from public.asked a where a.day < current_date - 1; end if;
  insert into public.asked as a (day, who, n) values (current_date, spend.who, spend.more)
    on conflict (day, who) do update set n = a.n + excluded.n returning a.n into total;
  return total;
end $$;
revoke execute on function public.spend(text, integer) from public, anon, authenticated;
grant execute on function public.spend(text, integer) to service_role;
notify pgrst, 'reload schema';
