scenario {
  name = "A Token leaving the field breaks up where it stood",
  desc = "Scapegoat's Sheep Tokens are destroyed by Dark Hole: the Tokens flash and break into shards in their zones instead of flying to the GY (they never reach it).",
  p0 = { hand = { "Scapegoat", "Dark Hole" } },
  p1 = { monsters = { { 46986414 } } },
}
activate "Scapegoat"
pass_until(0, "Idle")
shot "sheep"
activate "Dark Hole"
pass_until(0, "Idle")
-- After Dark Hole is shown: the Tokens and Dark Magician leave in turn.
shot("gone 1", { settle = false, ms = 900 })
for i = 2, 10 do
  shot("gone " .. i, { settle = false, ms = 120 })
end
shot "after"
expect(not grave(0):has "Sheep Token", "Tokens never reach the GY")
