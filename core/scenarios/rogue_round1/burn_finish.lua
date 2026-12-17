scenario {
  name = "Round 1: Hinotama then Sparks finish the duel",
  desc = "Yugi is down to 700 LP; Tristan's Hinotama (500) and Sparks (200) take the last of it.",
  p0 = { hand = { "Hinotama", "Sparks" } },
  p1 = { lp = 700 },
}
activate "Hinotama"
pass_until(0, "Idle")
expect_lp(8000, 200)
activate "Sparks"
for _ = 1, 10 do
  if result() then break end
  pass()
end
shot "the end"
expect(result() ~= nil and result().winner == 0, "Tristan wins on burn damage")
expect_lp(8000, 0)
