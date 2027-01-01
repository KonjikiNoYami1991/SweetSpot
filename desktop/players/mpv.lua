-- Sweet Spot for mpv. Put here by the Sweet Spot app, which also removes it.
-- While a video plays, the sound starts earlier by as much as Sweet Spot delays it, so lips and words
-- stay together. Music is left alone. Anything you set with Ctrl++ and Ctrl+- still counts on top.
local function home()
  local w = os.getenv('LOCALAPPDATA')
  if w then return w .. '\\Sweet Spot\\lag.txt' end
  local h = os.getenv('HOME') or ''
  return h .. (mp.get_property('platform') == 'darwin' and '/Library/Application Support/Sweet Spot/lag.txt' or '/.local/share/Sweet Spot/lag.txt')
end
local file = home()
local me = tostring(mp.get_property_native('pid') or require('mp.utils').getpid())
local mine = 0 -- how much earlier we made it, in seconds

-- The file says when it was written, the delay in milliseconds, and which processes Sweet Spot treats.
local function lag()
  local f = io.open(file, 'r')
  if not f then return 0 end
  local at, ms, here = tonumber(f:read('*l')), tonumber(f:read('*l')), false
  for l in f:lines() do here = here or l:match('^(%d+)') == me end
  f:close()
  -- An old file means that the app is gone.
  return at and ms and here and os.difftime(os.time(), at) < 30 and ms / 1000 or 0
end
local function film()
  local v = mp.get_property_native('current-tracks/video')
  return v and not v.image and not v.albumart
end
local function step()
  local want = film() and lag() or 0
  if math.abs(want - mine) > 0.0005 then
    mp.set_property_number('audio-delay', mp.get_property_number('audio-delay', 0) + mine - want)
    mine = want
  end
end
-- mpv can remember the delay of each file: ours must not be in there, or it would count twice.
mp.commandv('change-list', 'watch-later-options', 'remove', 'audio-delay')
mp.add_periodic_timer(0.5, step)
mp.register_event('file-loaded', step)
