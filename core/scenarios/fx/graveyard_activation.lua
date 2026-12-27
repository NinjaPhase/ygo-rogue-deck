-- Sangan, tributed for Cannon Soldier, activates in the Graveyard while a
-- second Sangan is still on the field.
scenario {
  name = "graveyard activation",
  desc = "Sangan comes up out of the Graveyard to activate",
  p0 = {
    deck = { "Silver Fang", "Kuriboh" },
    monsters = { { "Cannon Soldier", zone = 0 }, { "Sangan", zone = 1 }, { "Sangan", zone = 3 } },
  },
  p1 = { monsters = { { "Vorse Raider", zone = 3 } } },
}
activate("Cannon Soldier", { mon(0, 1) })
shot "sent"
if prompt().kind ~= "Idle" then activate("Sangan") end
shot("rising", { settle = false, ms = 200 })
shot("up", { settle = false, ms = 180 })
shot("burst", { settle = false, ms = 140 })
shot("back", { settle = false, ms = 220 })
shot "after"
expect(grave(0):has("Sangan"), "it is still in the Graveyard")
