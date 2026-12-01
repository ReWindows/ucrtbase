# ucrtbase

What `ucrtbase` looks like in every Windows build since Windows 10: its classes,
functions, types and vtables, recovered by [Windissect](https://github.com/razecrs/windissect).

46 distinct binaries so far. Each is one commit, tagged `bin-<key>`.
`windows.json` lists every Windows build and the binary it shipped.

Commits follow build numbers, not release dates. Windows 10 kept getting updates after
Windows 11 began, so a 2025 Windows 10 binary can sit before a 2021 Windows 11 one, and
neighbouring commits can be different Windows versions: compare two specific binaries
rather than reading a big diff between neighbours as one update.

Unofficial: not affiliated with or endorsed by Microsoft. This is analysis output only;
no Microsoft binaries or PDBs are stored here.

## Read it

- `headers/`: recovered C++ class headers.
- `rust/`: generated Rust bindings.
- `structure/`: everything Windissect knows, without addresses, one record per line.
  This is the part to diff.
- `layout/`: the addresses, by record.

## Compare two binaries

```sh
git diff bin-<old key> bin-<new key> -- structure headers
```

The full IR of each binary, with the evidence behind every claim, is attached to the
release of the same name. Without it, rebuild everything but the evidence from the repo:

```sh
windissect rewindows join . --without-build --out ir.json
windissect diff old.json ir.json --markdown-out changes.md
```

Binaries and PDBs come from Microsoft's symbol server, found through
[Winbindex](https://winbindex.m417z.com) by m417z.

## Binaries

| binary | first shipped in | analysis |
| --- | --- | ---: |
| `1436498001-60FDAA03FB7D47EA8D21C401D2309610-1` | Windows 10.0.10240.0 | 3 |
| `1473221400-EEE059E3F5F8437CBB4DCE19642BAF05-1` | Windows 10.0.10240.17113 | 3 |
| `1475207510-83C98F98E75B4AE0BC3BFC33602AE78C-1` | Windows 10.0.10240.17146 | 3 |
| `1488598793-3BFB4459CA394D4F98CB2551395C47F6-1` | Windows 10.0.10240.17319 | 3 |
| `1489856650-90081979DD374FC0ACC20C2FC9EEED50-1` | Windows 10.0.10240.17320 | 3 |
| `1493336490-A1A17DA3A01F473DB8F71D748ED9A94C-1` | Windows 10.0.10240.17394 | 3 |
| `1496482597-D35D0B6FB1AF4EE3BA3E84C2AFE65B59-1` | Windows 10.0.10240.17443 | 3 |
| `1497677535-82B68F8C68D04FAC959B4B04917ABDA2-1` | Windows 10.0.10240.17446 | 3 |
| `1499324771-D5C6F49ED71345639B7620226B557835-1` | Windows 10.0.10240.17488 | 3 |
| `1501699990-7182AFEF093544F79F88AE3AD205AECF-1` | Windows 10.0.10240.17533 | 3 |
| `1504583070-A1B4EBFAFD624E9288E10E217EAB12E5-1` | Windows 10.0.10240.17609 | 3 |
| `1505794382-7988D7F50B9E4BFCA4C96224B20F2908-1` | Windows 10.0.10240.17643 | 3 |
| `1512071952-D4F1400BC9F34A44B144E797AE12C029-1` | Windows 10.0.10240.17709 | 3 |
| `1518237056-1184EC50BF6D4EADB5F93EDB0766DBF7-1` | Windows 10.0.10240.17770 | 3 |
| `1519882140-C6079BBCCE5F4B00B7477870E78AC392-1` | Windows 10.0.10240.17797 | 3 |
| `1524889957-8496837DFC034C14B06122FBB4BE533D-1` | Windows 10.0.10240.17861 | 3 |
| `1540438485-C7AD3543B82B42E99F8FFC0D1085D527-1` | Windows 10.0.10240.18036 | 3 |
| `1554179317-4427A0482CEC462F929F0A401E08FD56-1` | Windows 10.0.10240.18186 | 3 |
| `1556863019-7A6F3F46603042D58F2E2D0EB694E871-1` | Windows 10.0.10240.18215 | 3 |
| `1646196402-11AA2043F38A4279861C813C23E539FD-1` | Windows 10.0.10240.19235 | 3 |
| `1726719640-F69AADDDFB5E4A47A867D66A0F4943FA-1` | Windows 10.0.10240.20796 | 3 |
| `1446171027-58420F26890B405289C02D8885F0D4E6-1` | Windows 10.0.10586.0 | 3 |
| `1488597218-43B1A4804B704514900082317776BFD9-1` | Windows 10.0.10586.839 | 3 |
| `1501351590-E4DEC669CA594D7CB3FC4F35C8445AE0-1` | Windows 10.0.10586.1045 | 3 |
| `1504584148-28E0E0599EF94A3AACB16534E502F99D-1` | Windows 10.0.10586.1106 | 3 |
| `1505364089-5B29696CAC5244239DEB7F9EA34E46BD-1` | Windows 10.0.10586.1176 | 3 |
| `1518236298-CE3074F078A944DEACF6456C60C7EFB2-1` | Windows 10.0.10586.1417 | 3 |
| `1519881092-42A2738798FC4B92B7D6CF406746B7CC-1` | Windows 10.0.10586.1478 | 3 |
| `1468635061-5347FBF2D7FD4C99A15D54787482262A-1` | Windows 10.0.14393.0 | 3 |
| `1504759877-9B04B7C9A83F4241B6385CABAB6EA636-1` | Windows 10.0.14393.1715 | 3 |
| `1505700719-A418922B14C94AF39C9BFE2D5E49A335-1` | Windows 10.0.14393.1770 | 3 |
| `1518471699-9C034E59F3DA43A1B17B7763BEFDA123-1` | Windows 10.0.14393.2097 | 3 |
| `1534995070-60FBCC886D644817811A2A99A1A9FE18-1` | Windows 10.0.14393.2457 | 3 |
| `1541045916-D8B5B62057474836B1A89297C0433094-1` | Windows 10.0.14393.2639 | 3 |
| `1550368328-8B9E986762434B61BF5322E4A6E7A180-1` | Windows 10.0.14393.2828 | 3 |
| `1551852060-FE175285B6A74774849AB615D1063C02-1` | Windows 10.0.14393.2848 | 3 |
| `1552542178-91CDCABCF9064E34BCCCD11C01FCC467-1` | Windows 10.0.14393.2879 | 3 |
| `1558408166-327103177C994904BA5C2BBBE08EC333-1` | Windows 10.0.14393.2999 | 3 |
| `1586577569-FB16A8A30FFD4D868EA1F6402B3143F8-1` | Windows 10.0.14393.3659 | 3 |
| `1727398137-B512B6DE225F426FA050C5A5E1414447-1` | Windows 10.0.14393.7428 | 3 |
| `1767837213-E89513E2CA234A5E96D74449EA227E54-1` | Windows 10.0.14393.8783 | 3 |
| `1776014289-66C58471DA634820B252D5833048E4D8-1` | Windows 10.0.14393.9060 | 3 |
| `1783742083-3138CF7471F746E49E71EF6601661E4F-1` | Windows 10.0.14393.9339 | 3 |
| `1788318610-F9A8D9C3B74C40B093B0327324D13021-1` | Windows 10.0.14393.9514 | 3 |
| `1791546310-0ADFAC1265F6494C8994F4E5CA7E667F-1` | Windows 10.0.14393.9612 | 3 |
| `2939040267-A3DD922BFCDDC1BB0AB850CD9E791CD0-1` | Windows 10.0.15063.0 | 3 |
