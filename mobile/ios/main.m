// iPhone host for the Rust static library. Miniquad calls UIApplicationMain.
#import <UIKit/UIKit.h>

extern void steady_main(void);

void steady_haptic(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
        static UIImpactFeedbackGenerator *generator;
        if (!generator) {
            generator = [[UIImpactFeedbackGenerator alloc] initWithStyle:UIImpactFeedbackStyleLight];
        }
        [generator impactOccurred];
    });
}

int main(int argc, char **argv) {
    @autoreleasepool {
        steady_main();
    }
    return 0;
}

void steady_theme_icon(int index) {
    dispatch_async(dispatch_get_main_queue(), ^{
        UIApplication *app = UIApplication.sharedApplication;
        if (!app.supportsAlternateIcons || index < 0 || index >= 6) return;
        NSString *name = index == 0 ? nil : @[@"", @"paper", @"mint", @"monochrome", @"sunset", @"ocean"][index];
        if (app.alternateIconName == name || [app.alternateIconName isEqualToString:name]) return;
        [app setAlternateIconName:name completionHandler:^(NSError *error) {
            if (error) NSLog(@"Theme icon: %@", error.localizedDescription);
        }];
    });
}

void steady_project(int releases) {
    dispatch_async(dispatch_get_main_queue(), ^{
        NSString *path = releases ? @"https://github.com/abhie7/steady-lanes-rust-game/releases/latest" : @"https://github.com/abhie7/steady-lanes-rust-game";
        [UIApplication.sharedApplication openURL:[NSURL URLWithString:path] options:@{} completionHandler:nil];
    });
}
