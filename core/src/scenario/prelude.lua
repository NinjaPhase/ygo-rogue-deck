-- Helpers every scenario script gets (loaded before the script).

-- A list of card names with :has(name) and :count(name).
local List = {}
List.__index = List
function List:count(name)
  local n = 0
  for _, v in ipairs(self) do
    if string.lower(v) == string.lower(name) then n = n + 1 end
  end
  return n
end
function List:has(name) return self:count(name) > 0 end
List.__tostring = function(self) return "[" .. table.concat(self, ", ") .. "]" end

local function pile(which)
  return function(p) return setmetatable(_pile(p, which), List) end
end
hand = pile("hand")
grave = pile("grave")
deck = pile("deck")
banished = pile("banished")
extra = pile("extra")

-- Card refs: where a card is.
function mon(p, z) return _ref(p, "Monster", z) end
function st(p, z) return _ref(p, "SpellTrap", z) end
function field_zone(p) return _ref(p, "FieldZone", 0) end
function hand_ref(p, i) return _ref(p, "Hand", i) end
function gy(p, i) return _ref(p, "Grave", i) end

-- The name of the card at a ref, or nil.
function name_at(r)
  local c = card(r)
  return c and c.name
end

local function show(v)
  if type(v) == "table" then
    local mt = getmetatable(v)
    if mt and mt.__tostring then return tostring(v) end
    local parts = {}
    for k, x in pairs(v) do parts[#parts + 1] = tostring(k) .. "=" .. show(x) end
    table.sort(parts)
    return "{" .. table.concat(parts, ", ") .. "}"
  end
  return tostring(v)
end

function expect_eq(got, want, msg)
  local label = msg or "value"
  return expect(got == want, label .. ": expected " .. show(want) .. ", got " .. show(got), label .. " = " .. show(got))
end

function expect_lp(a, b)
  expect_eq(lp(0), a, "p0 LP")
  expect_eq(lp(1), b, "p1 LP")
end

-- expect_prompt{ player = 1, kind = "ChooseTargets" }
function expect_prompt(spec)
  local p = prompt()
  local ok = (spec.player == nil or p.player == spec.player)
    and (spec.kind == nil or string.lower(p.kind) == string.lower(spec.kind))
  return expect(ok, "prompt " .. show(spec) .. " (now p" .. p.player .. " " .. p.detail .. ")")
end

-- expect_card(mon(1, 0), "Celtic Guardian") or expect_card(mon(1, 0), nil)
function expect_card(r, want, msg)
  return expect_eq(name_at(r), want, msg or "card there")
end

-- "activate(\"Pot of Greed\")" for messages.
local function call_text(kind, ...)
  local parts = {}
  for _, a in ipairs({ ... }) do
    parts[#parts + 1] = type(a) == "string" and string.format("%q", a) or show(a)
  end
  return tostring(kind) .. "(" .. table.concat(parts, ", ") .. ")"
end

function expect_can(kind, ...)
  local what = call_text(kind, ...)
  return expect(can(kind, ...), what .. " should be legal but isn't", "can " .. what)
end

function expect_cannot(kind, ...)
  local what = call_text(kind, ...)
  return expect(not can(kind, ...), what .. " should not be legal but is", "cannot " .. what)
end
