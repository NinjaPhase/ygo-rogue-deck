scenario {
  name = "A Field Spell's art lies under the zones",
  desc = "Yami face-up in the Field Zone: its artwork is stretched under both players' Monster and Spell & Trap Zones; then the opponent's Umi covers their half.",
  p0 = { field = "Yami", monsters = { { "Celtic Guardian" }, { "Mystical Elf", "def" } }, spell_traps = { { "Trap Hole" } } },
  p1 = { monsters = { { "Man-Eater Bug", "set" } }, spell_traps = { { "Swords of Revealing Light", "up" } } },
}
shot "one field spell"
