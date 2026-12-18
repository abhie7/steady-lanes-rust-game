# Run Steady Lanes on iPhone

This device project includes the compiled ARM64 Rust game, UIKit host, icon catalog and notices. Use full Xcode on a Mac. Open SteadyLanes.xcodeproj and select the SteadyLanes target. Under Signing & Capabilities, select your Apple team and an available bundle identifier. Connect a trusted iPhone with Developer Mode enabled, select it as the destination and press Run. Repeat for a second phone registered with the team. For invited remote testers, archive with an enrolled team and distribute through TestFlight.

To rebuild this project from the source repository, run scripts/ios.sh. It stages the complete Xcode project under target/ios-device and writes a portable project ZIP under dist.
