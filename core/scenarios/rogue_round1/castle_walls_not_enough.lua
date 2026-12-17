scenario {
  name = "Round 1: Castle Walls is not enough against Masaki",
  desc = "Tristan's Masaki (ATK 1100) attacks Yugi's Curtain of the Dark Ones in Defense (DEF 500). "
    .. "Castle Walls makes it 1000 DEF, still too little: it is destroyed and nobody takes damage.",
  phase = "Battle",
  p0 = { monsters = { { "Masaki the Legendary Swordsman" } } },
  p1 = { lp = 3000, monsters = { { "Curtain of the Dark Ones", "def" } }, spell_traps = { { "Castle Walls" } } },
}
attack(0, 0)
pass_until(1, "Window")
activate("Castle Walls", { mon(1, 0) })
pass_until(0, "Idle")
shot "after battle"
expect(grave(1):has "Curtain of the Dark Ones", "the defender was destroyed")
expect_card(mon(1, 0), nil)
expect_lp(8000, 3000)
