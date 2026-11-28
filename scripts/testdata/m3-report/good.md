# M3 AM62P report (fixture)

Date: 2026-12-01

## Board, BSP, kernel and panel

- Board: Verdin AM62P
- BSP: Torizon fixture 1.0
- Kernel: 6.6.0-fixture
- Panel: fixture panel 1280x800

## Console (trace buffer)

```
SCENE 1 two-plane base+overlay commits=2 latched=2
SCENE 2 move commits=3 latched=3
SCENE 3 release commits=1 latched=1
SCENE 4 refused-format refused=1
SCENE 5 refused-overlap refused=1
SCENE 6 blend commits=2 latched=2
SCENE 7 z-order commits=2 latched=2
SCENE 8 final commits=1 latched=1
RESULT PASS
```

## Photographs and camera-check

![scene 1](../am62p-photo-manifest/photos/scene1.png)

- Scene 1: camera-check PASS

![scene 2](../am62p-photo-manifest/photos/scene2.png)

- Scene 2: camera-check PASS

![scene 3](../am62p-photo-manifest/photos/scene3.png)

- Scene 3: camera-check PASS

![scene 4](../am62p-photo-manifest/photos/scene4.png)

- Scene 4: camera-check PASS

![scene 5](../am62p-photo-manifest/photos/scene5.png)

- Scene 5: camera-check PASS

![scene 6](../am62p-photo-manifest/photos/scene6.png)

- Scene 6: camera-check PASS

![scene 7](../am62p-photo-manifest/photos/scene7.png)

- Scene 7: camera-check PASS

![scene 8](../am62p-photo-manifest/photos/scene8.png)

- Scene 8: camera-check PASS

## Restore and Torizon confirmation

Restored firmware name and state; rebooted into the Torizon chain.
Torizon up over ssh, confirmed 2026-12-01.
