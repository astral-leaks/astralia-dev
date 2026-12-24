# Astralia in-game commands

[日本語](commands.ja.md) · [简体中文](commands.zh-CN.md)

Send one command per message to **astralia**. Replies start in English. Your language and five enemy presets are saved per player across game and server restarts.

Angle brackets mark required values and square brackets mark optional ones. Omit the brackets and choose one option for entries such as `on/off`. The leading slash is usually optional.

## Basics and travel

| Command | Effect |
|---|---|
| `/lan` | Show the current reply language. |
| `/lan en` | Switch to English (default). |
| `/lan jp` | Switch to Japanese. |
| `/lan cn` | Switch to Simplified Chinese. |
| `/help` | Show in-game help. |
| `/pos` | Show scene ID, coordinates and active character ID. |
| `/tp <x> <y> <z> [scene]` | Teleport within the current scene or specify a scene ID. Alias `/teleport`. |
| `/warp <scene>` | Go to a supported scene entrance. Use `/warp dff` for Teyvat. |
| `/uid <text>` | Set the UID watermark using up to 200 bytes of printable text. The slash is required. |
| `/uid reset` | Restore the default display, `astralia`. Alias `/uid default`. |

## Party and combat

| Command | Effect |
|---|---|
| `/h` | Fully heal the party. Also accepts `h`. |
| `/h h` | Set each member to 50% of maximum HP, even if currently above 50%. |
| `/er full` | Refill the party’s Energy once. |
| `/er <on/off>` | Toggle unlimited Energy. The alias `/energy` takes the same arguments. |
| `/st full` | Restore Stamina once. |
| `/st <on/off>` | `on` enables Stamina costs and `off` disables them. |
| `/skc <on/off>` | `on` removes skill cooldowns. Use `/skc off` or `/sk con off` to restore them. |
| `/give c<N>` | Set the active character’s Constellation from 0 to 6. Example `/give active c6`. |
| `/give team c<N>` | Set Constellations for the current party to 0–6. |
| `/give allc c<N>` | Set Constellations for all characters to 0–6. |
| `/give allc max` | Max out all characters, including C6. |
| `/status` | Show the active character’s stat overrides. |
| `/status <stat><value> ...` | Update up to seven distinct stats. Other overrides stay in effect. |
| `/status ccc` | Show buffs on the active character. |
| `/status cl` | Clear all overrides for the active character. |

Try `/status hp10000 atk1200 em300 cr70% cd150% charge200%`. Use flat values for `hp atk def em` and percentages for CRIT Rate, CRIT DMG and Energy Recharge (`cr cd charge`). The percent sign is optional.

## Elements

Use either value with `/give set`.

| Element | Values |
|---|---|
| `風 / Anemo` | anemo, wind |
| `岩 / Geo` | geo, rock |
| `雷 / Electro` | electro, electric |
| `草 / Dendro` | dendro, grass |
| `水 / Hydro` | hydro, water |
| `炎 / Pyro` | pyro, fire |
| `氷 / Cryo` | cryo, ice |

## Items and equipment

| Command | Effect |
|---|---|
| `/give <itemID> [x<count>]` | Add the requested quantity up to the inventory cap. Defaults to one. |
| `/give <weaponID> r<N> [lv<N>] [x<count>]` | Include refinement to identify a weapon. Use R1–5, level 1–90 within the weapon limit and 1–100 copies. Example `/give 11501 lv70 r3 x2`. |
| `/give alli max` | Fill materials up to their inventory limits. |
| `/give allw max` | Max out the level and refinement of each weapon. |
| `/give allw [r<N>]` | Give all weapons at the specified refinement (default R1). Each weapon must support it. |
| `/give alla max` | Ensure one level 20 copy of each artifact. |
| `/art <slot> main <stat>` | Change the main stat of the active character’s equipped artifact. |
| `/art <slot> sub <stat> <value>` | Adjust a substat to the nearest available value. Example `/art goblet sub cr 7.8`. |
| `/<setID> [slot] <main> <sub1> <sub2> <sub3> <sub4>` | Give one piece. Use `all` or omit the slot to receive the set’s available pieces. |

The alias for `/art` is `/artifact`. Slots are `flower`, `plume`, `sands`, `goblet` and `circlet`. For editing, numbers 1–5 correspond to that order.

For a goblet, try `/15049 杯 cryo hp300 atk19 cr3.9% cd7.8%`. Pick four distinct substats different from the main stat. Flowers and plumes have fixed main stats.

## Inventory removal

**Back up your save before running these commands.** They affect more than the current party.

| Command | Effect |
|---|---|
| `/cl c` | Keep only the active character and reset parties. |
| `/cl w` | Delete all weapons except the active character’s equipped weapon. |
| `/cl a` | Clear bulk artifacts and unequip inactive characters’ artifacts. |
| `/cl i` | Clear materials and ores and reset the ornament. |

## Spawning enemies and DPS Lab

| Command | Effect |
|---|---|
| `/spawn <enemyID> [lv<N>] [x<N>]` | Spawn 1–30 enemies at level 1–200. Defaults to one at level 1. Options work in either order. |
| `/spawn random [lv<N>] [x<N>]` | Spawn random enemies. Try `/spawn random lv80 x3`. |
| `/spawn set <slot>` | Save the current enemy IDs to slot 1–5, replacing its contents. Levels and positions are excluded. |
| `/spawn <slot> [lv<N>] [x<N>]` | Recall a saved group. Example `/spawn 1 lv80 x2`. |
| `/spawn <slot> cl` | Erase the saved group in that slot. |
| `/kill` | Defeat one nearby enemy. |
| `/kill all` | Defeat all eligible enemies except fixed placements. |
| `/god <on/off>` | Toggle invulnerability for current and future summons. Resets at login. |
| `/spawn god [on/off]` | Same effect. Also accepts `/spawn allc`. Defaults to on. |
| `/give set <element>` | Lock the nearest summon’s elemental aura. Use `/give set cl` to clear all locks. |
| `/dps <on/off>` | Show or hide measurements in DPS Lab. |

Up to 300 enemies can be active, including recalled groups.

## Display and events

| Command | Effect |
|---|---|
| `/scr <N>` | Request an aspect ratio through the window helper. 1 = monitor, 2 = 16:9, 3 = 4:3, 4 = 21:9, 5 = 3:2. |
| `/npc <N>` | Spawn an NPC by list number, starting at 1. |
| `/npc all` | Place all extra NPCs. Use `/npc cl` to remove them. |
| `/quest <ID>` | Replay a quest. Use `/quest sub <ID>` to select a child when IDs overlap. |
| `/quest` | Show replay progress. Alias `/quest status`. |
| `/quest talk` | Request dialogue near the replay target. |
| `/quest next` | Skip the current step. |
| `/quest stop` | Stop replay and restore saved progress. |
| `/spam` | Send 30 chat replies for display testing. |
