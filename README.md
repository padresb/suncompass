# Sun Compass for VioletOS

Drag the colored time bar to see where the sun will be. Fine-tune with the one-minute buttons, jump to sunrise or sunset, or tap **Now** to return to the live clock.

<img src="sundial.png" width="295" alt="Afternoon sun west of center over a golden daily arc, with local times and shadow ratio"> <img src="cities.png" width="295" alt="Manual city choices and an optional current location control">

## Reading the dial

North is up. The rim is the horizon and the center is overhead. The solid ray shows the selected bearing clockwise from true north. The arc connects daylight positions, with a dot at each hour. The dotted rays show sunrise and sunset. A hollow blue marker on the rim means the sun is below the horizon. The phone does not have to be aligned with north to calculate a bearing.

Shadow length is expressed as a multiple of object height on level ground. The app leaves the value blank at or below zero elevation. The timeline uses solar altitude bands of −6° to −4° for blue hour and −4° to +6° for golden hour. These are planning estimates. Clouds and local terrain can change the light.

## Places and dates

The date arrows keep the selected local clock time when possible. A spring-forward gap moves to the next available minute. Both occurrences of a repeated hour appear on the time bar with their respective zone abbreviations.

The first city comes from Violet's clock settings. Tap **City** to compare any of the 20 built-in cities at the same instant. City locations are approximate centers. **Use current location** requests a foreground fix and uses the clock settings for its time zone. Check that zone when traveling. A test fix is labeled. The app keeps coordinates in memory and requests no network access. A denied or unavailable location leaves the previous city available.

## Calculations and tests

Solar coordinates use a Julian-century approximation based on Meeus and [NOAA's solar calculation notes](https://gml.noaa.gov/grad/solcalc/calcdetails.html). Sunrise and sunset use a geometric center altitude of −0.833°. The altitude readout uses the geometric center without atmospheric refraction. The test for Colorado compares bearings, height and both crossing times with Reda and Andreas, *Solar Position Algorithm for Solar Radiation Applications*, NREL/TP-560-34302, table A5.1.

Place the repository under `apps/suncompass` in a Violet Agent Rust workspace. From the workspace root run

```sh
cargo test --offline -p suncompass
./build suncompass
```

Use the packaged build to include the location manifest. The nine host tests cover the published example, both hemispheres, polar day and night, shadow limits, all cities, daylight-saving transitions, simulated location responses, gestures and rendering. Set `SUN_FRAMES` to an existing directory to record the host views. The AArch64 build passed Violet's checks. Live location and physical handset behavior remain unverified.

Built by [@padresb](https://github.com/padresb) for [Immortal-Protocols/VioletOS#197](https://github.com/Immortal-Protocols/VioletOS/issues/197).
