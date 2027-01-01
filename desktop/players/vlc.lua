-- Sweet Spot for VLC. Put here by the Sweet Spot app, which also removes it.
-- While a video plays, the sound starts earlier by as much as Sweet Spot delays it, so lips and words
-- stay together. Music is left alone. Anything you set with J and K still counts on top.
local function home()
  local w = os.getenv('LOCALAPPDATA')
  if w then return w .. '\\Sweet Spot\\lag.txt' end
  local h = os.getenv('HOME') or ''
  return h .. (vlc.config.userdatadir():find('/Library/', 1, true) and '/Library/Application Support/Sweet Spot/lag.txt' or '/.local/share/Sweet Spot/lag.txt')
end
local file, mine, playing = home(), 0, nil -- `mine`: how much earlier we made it, in milliseconds

-- The file says when it was written, the delay in milliseconds, and which programs Sweet Spot treats.
local function lag()
  local f = io.open(file, 'r')
  if not f then return 0 end
  local at, ms, here = tonumber(f:read('*l')), tonumber(f:read('*l')), false
  for l in f:lines() do here = here or l:lower():match('^%d+\tvlc') ~= nil end
  f:close()
  -- An old file means that the app is gone.
  return at and ms and here and os.difftime(os.time(), at) < 30 and ms or 0
end
local function step()
  local input = vlc.object.input()
  if not input then mine, playing = 0, nil return end
  -- VLC starts every file from no delay.
  local item = vlc.input.item()
  local id = item and item:uri()
  if id ~= playing then mine, playing = 0, id end
  local want = vlc.object.vout() and lag() or 0
  if want ~= mine then
    vlc.var.set(input, 'audio-delay', vlc.var.get(input, 'audio-delay') + (mine - want) * 1000)
    mine = want
  end
end
while true do
  pcall(step)
  vlc.misc.mwait(vlc.misc.mdate() + 500000)
end
