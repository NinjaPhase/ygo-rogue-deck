scenario {
  name = "Round 1: Dust Tornado destroys Castle Walls and Sets Hinotama",
  desc = "Tristan's Dust Tornado destroys Yugi's set Castle Walls, then Sets Hinotama from his hand.",
  p0 = { hand = { "Hinotama" }, spell_traps = { { "Dust Tornado" } } },
  p1 = { lp = 3000, spell_traps = { { "Castle Walls" } } },
}
shot "before"
activate("Dust Tornado", { st(1, 0), hand_ref(0, 0) })
pass_until(0, "Idle")
shot "after"
expect(grave(1):has "Castle Walls", "Castle Walls was destroyed")
expect(grave(0):has "Dust Tornado", "Dust Tornado resolved")
expect_eq(#hand(0), 0, "Hinotama left the hand")
local set_at = nil
for z = 0, 4 do
  if name_at(st(0, z)) == "Hinotama" then set_at = z end
end
expect(set_at ~= nil, "Hinotama is Set on the field")
expect_eq(card(st(0, set_at)).pos, "set", "Hinotama is face-down")
