# Wildcards

Sigils that play with the circuit itself: its groups, Ranks, slots and spares.

How the text reads, and every group, is in [COMMON_SIGILS.md](../COMMON_SIGILS.md).

A normal sigil counts for 2 groups. Most of these count for none, which is their real
cost: one in 3 slots leaves only 2 sigils to make a Rank.

## Sigils

| In game | Sigil | Effect | Tainted | Groups | Rarity |
|:-:|---|---|---|---|---|
|  | **Joker** | Before each Duel, choose 1 group. This sigil is in that group. | **Marked Joker:** You cannot choose the group you chose for your last Duel. | Any 1 | Ultra |
|  | **Keystone** | Your groups with only 1 sigil are Rank I. | **Crumbling Keystone:** Your groups cannot be higher than Rank II. | None | Ultra |
|  | **Masquerade Ticket** | All monsters you control are treated as focus monsters. | **Expired Ticket:** Monsters you control that are focus monsters only because of this effect lose 200 ATK. | Barrier, Reflection Mirror | Ultra |
|  | **Hourglass** | Once per Duel, you can raise the Rank of each of your active groups by 1 until the end of this turn (max. Rank III). | **Cracked Hourglass:** During your next turn, each of your active groups is 1 Rank lower (min. Rank I). | None | Super |
|  | **Tracing Paper** | Before each Duel, choose 1 of your other sigils. This sigil has the same effect as that sigil. | **Smudged Paper:** Any ATK, DEF, damage, LP or coins from that effect are halved. | None | Super |
|  | **Spare Key** | Once per Duel, during your Standby Phase, you can swap 1 of your other sigils with 1 of your spares. | **Bent Key:** The spare you swap in is in no groups for the rest of the Duel. | None | Super |
|  | **Fortune Cookie** | At the start of the Duel: This sigil joins 2 random groups of your other sigils until the end of the Duel. | **Stale Cookie:** This sigil joins 1 group instead of 2. | 2 random | Rare |
|  | **Patchwork Quilt** | Monsters you control gain 100 ATK for each of your active groups. | **Unravelled Quilt:** Monsters you control lose 100 ATK for each of your sigils that is in no active group. | None | Rare |
|  | **Odd Sock** | While none of your groups are active, monsters you control gain 600 ATK. | **Lost Sock:** While any of your groups are active, monsters you control lose 300 ATK. | None | Rare |

## Where they are good

| Sigil | Take it when | Leave it when |
|---|---|---|
| **Joker** | A group is 1 sigil short of its next Rank | You have only one pair |
| **Keystone** | Your sigils share nothing: 2 others make up to 4 groups Rank I | You have 3 of one group |
| **Masquerade Ticket** | Your Deck mixes Types, but your groups need focus monsters | Your Deck is all focus monsters |
| **Hourglass** | Your Rank III wins Duels (Round Table, Storybook, Lone Wolf) | Your groups are Rank III already |
| **Tracing Paper** | One sigil is your whole plan: a second Anvil, Slingshot or Thrown Gauntlet | Your best effect is once per Duel |
| **Spare Key** | You have good spares: open with a search sigil, then swap it for ATK | You have no spares |
| **Fortune Cookie** | All your sigils are in the same 2 groups: it always joins both | Your groups are scattered |
| **Patchwork Quilt** | Many small groups, best with Keystone | One big group |
| **Odd Sock** | The first Duels, before anything matches | You have any pair |

## To settle

- **Tracing Paper** copies an effect that says "once per turn": is that 2 uses per turn?
  (Suggested: yes, as they are 2 sigils.)
- **Fortune Cookie** and **Joker** with the most copies of a group: a 5th sigil in it does
  nothing, as Rank III is the last.
- **Spare Key** changes Ranks during a Duel. `ranks-are-read-live` already covers it.
