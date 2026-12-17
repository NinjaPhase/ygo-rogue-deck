scenario {
  name = "Barrel Dragon tosses three coins, shown flipping side by side",
  desc = "The coin animation: three coins flip one after another and land on their results. Mid-effect pictures follow the flips.",
  p0 = { monsters = { { "Barrel Dragon" } } },
  p1 = { monsters = { { "Blue-Eyes White Dragon" } } },
}
activate(mon(0, 0), { mon(1, 0) })
pass_until(0, "Idle")
expect_event { name = "CoinToss" }
-- Pictures through the tosses (after the card is shown), ending with all
-- three landed.
shot("coins 1", { settle = false, ms = 1200 })
for i = 2, 7 do
  shot("coins " .. i, { settle = false, ms = 300 })
end
shot "after"
