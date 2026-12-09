// Reads what the author's screen shows of one app, from outside the app, as macOS itself reports it.
// support/screen.mjs compiles this file with clang and runs it; nothing here touches the app, the
// author's windows, their focus or their preferences: it only reads.
//
//   screen-probe watch <binary>   Until it is sent SIGTERM, prints one JSON line when it starts and then
//                                 one for each thing the author could notice of the app whose executable
//                                 is <binary> (it may not be running yet):
//                                   {"kind":"focus", ...}    an app became the frontmost one, the app that
//                                                            holds the keyboard focus; the first line says
//                                                            which one it was when the watch began;
//                                   {"kind":"exposed", ...}  a window of that app is ordered in and lies,
//                                                            wholly or partly, on a display;
//                                   {"kind":"regular", ...}  that app is one macOS lists as regular, in the
//                                                            Dock and the app switcher, even for a moment.
//   screen-probe inspect <pid>    Prints one JSON object: the displays, the windows of that process (the
//                                 window server's own list, off-screen ones included), its activation
//                                 policy, the apps that macOS lists in the Dock and the app switcher
//                                 (the regular ones), the Dock's own icons read through accessibility,
//                                 and the frontmost app.
#import <AppKit/AppKit.h>
#import <ApplicationServices/ApplicationServices.h>
#import <CoreGraphics/CoreGraphics.h>

static volatile sig_atomic_t stopping = 0;
static void onTerm(int sig) { (void)sig; stopping = 1; }

static NSDictionary *describeApp(NSRunningApplication *app) {
  if (!app) return @{};
  return @{
    @"pid" : @(app.processIdentifier),
    @"name" : app.localizedName ?: @"",
    @"bundle" : app.bundleIdentifier ?: @"",
    @"executable" : app.executableURL.path ?: @"",
  };
}

static void emit(id object) {
  NSData *data = [NSJSONSerialization dataWithJSONObject:object options:0 error:nil];
  fwrite(data.bytes, 1, data.length, stdout);
  fputc('\n', stdout);
  fflush(stdout);
}

static double nowMs(void) { return [[NSDate date] timeIntervalSince1970] * 1000.0; }

/** The path with its symbolic links resolved by the C library (Foundation turns /private/tmp into /tmp). */
static NSString *resolved(NSString *path) {
  char buffer[PATH_MAX];
  if (!path || !realpath(path.fileSystemRepresentation, buffer)) return path;
  return [NSString stringWithUTF8String:buffer];
}

static BOOL isTheApp(NSRunningApplication *app, NSString *binary) {
  return app.executableURL && [resolved(app.executableURL.path) isEqualToString:resolved(binary)];
}

static BOOL touchesADisplay(CGRect window) {
  uint32_t count = 0;
  CGDirectDisplayID ids[32];
  CGGetActiveDisplayList(32, ids, &count);
  for (uint32_t i = 0; i < count; i++) {
    CGRect shared = CGRectIntersection(window, CGDisplayBounds(ids[i]));
    if (!CGRectIsNull(shared) && !CGRectIsEmpty(shared)) return YES;
  }
  return NO;
}

/** Windows of the app that an author could see: ordered in, drawn, not a speck, and on a display. */
static void lookForExposedWindows(NSString *binary, NSMutableSet *reported) {
  NSArray *all = (__bridge_transfer NSArray *)CGWindowListCopyWindowInfo(kCGWindowListOptionAll, kCGNullWindowID);
  for (NSDictionary *w in all) {
    if (![w[(id)kCGWindowIsOnscreen] boolValue] || [w[(id)kCGWindowAlpha] doubleValue] <= 0) continue;
    CGRect b = CGRectZero;
    CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)w[(id)kCGWindowBounds], &b);
    if (b.size.width < 100 || b.size.height < 100 || !touchesADisplay(b)) continue;
    NSNumber *number = w[(id)kCGWindowNumber];
    if ([reported containsObject:number]) continue;
    NSNumber *pid = w[(id)kCGWindowOwnerPID];
    if (!isTheApp([NSRunningApplication runningApplicationWithProcessIdentifier:pid.intValue], binary)) continue;
    [reported addObject:number];
    emit(@{ @"kind" : @"exposed", @"pid" : pid, @"at" : @(nowMs()),
            @"x" : @(b.origin.x), @"y" : @(b.origin.y), @"width" : @(b.size.width), @"height" : @(b.size.height) });
  }
}

/** The app becoming one macOS lists as regular — in the Dock and the app switcher — even for a moment. */
static void lookForRegularApp(NSString *binary, NSMutableSet *reported) {
  for (NSRunningApplication *a in NSWorkspace.sharedWorkspace.runningApplications) {
    if (!isTheApp(a, binary)) continue;
    if (a.activationPolicy != NSApplicationActivationPolicyRegular) continue;
    NSNumber *pid = @(a.processIdentifier);
    if ([reported containsObject:pid]) continue;
    [reported addObject:pid];
    NSMutableDictionary *line = [describeApp(a) mutableCopy];
    line[@"kind"] = @"regular";
    line[@"at"] = @(nowMs());
    emit(line);
  }
}

static int watch(NSString *binary) {
  signal(SIGTERM, onTerm);
  signal(SIGINT, onTerm);
  __block pid_t last = -1;
  void (^note)(NSString *, NSRunningApplication *) = ^(NSString *how, NSRunningApplication *app) {
    if (!app || app.processIdentifier == last) return;
    last = app.processIdentifier;
    NSMutableDictionary *line = [describeApp(app) mutableCopy];
    line[@"kind"] = @"focus";
    line[@"at"] = @(nowMs());
    line[@"how"] = how;
    emit(line);
  };
  NSNotificationCenter *center = NSWorkspace.sharedWorkspace.notificationCenter;
  id token = [center addObserverForName:NSWorkspaceDidActivateApplicationNotification
                                 object:nil
                                  queue:nil
                             usingBlock:^(NSNotification *notice) {
                               note(@"activated", notice.userInfo[NSWorkspaceApplicationKey]);
                             }];
  note(@"start", NSWorkspace.sharedWorkspace.frontmostApplication);
  NSMutableSet *reported = [NSMutableSet set];
  NSMutableSet *reportedRegular = [NSMutableSet set];
  // A timer gives the run loop something to wait on, so each turn lasts its 20 ms instead of spinning.
  [NSTimer scheduledTimerWithTimeInterval:1 repeats:YES block:^(NSTimer *timer) { (void)timer; }];
  while (!stopping) {
    [[NSRunLoop currentRunLoop] runMode:NSDefaultRunLoopMode beforeDate:[NSDate dateWithTimeIntervalSinceNow:0.02]];
    note(@"looked", NSWorkspace.sharedWorkspace.frontmostApplication);
    lookForExposedWindows(binary, reported);
    lookForRegularApp(binary, reportedRegular);
  }
  [center removeObserver:token];
  return 0;
}

static NSString *textAttribute(AXUIElementRef element, CFStringRef name) {
  CFTypeRef value = NULL;
  if (AXUIElementCopyAttributeValue(element, name, &value) != kAXErrorSuccess || !value) return nil;
  NSString *text = nil;
  if (CFGetTypeID(value) == CFStringGetTypeID()) {
    text = (__bridge_transfer NSString *)value;
  } else if (CFGetTypeID(value) == CFURLGetTypeID()) {
    text = ((__bridge NSURL *)value).path;
    CFRelease(value);
  } else {
    CFRelease(value);
  }
  return text;
}

/** The icons of the Dock, as its accessibility tree lists them; nil when the tree cannot be read. */
static NSArray *dockIcons(void) {
  NSRunningApplication *dock = [NSRunningApplication runningApplicationsWithBundleIdentifier:@"com.apple.dock"].firstObject;
  if (!dock) return nil;
  AXUIElementRef root = AXUIElementCreateApplication(dock.processIdentifier);
  CFTypeRef lists = NULL;
  if (AXUIElementCopyAttributeValue(root, kAXChildrenAttribute, &lists) != kAXErrorSuccess || !lists) return nil;
  NSMutableArray *icons = [NSMutableArray array];
  for (id list in (__bridge_transfer NSArray *)lists) {
    CFTypeRef items = NULL;
    if (AXUIElementCopyAttributeValue((__bridge AXUIElementRef)list, kAXChildrenAttribute, &items) != kAXErrorSuccess || !items) continue;
    for (id item in (__bridge_transfer NSArray *)items) {
      AXUIElementRef icon = (__bridge AXUIElementRef)item;
      CFTypeRef running = NULL;
      AXUIElementCopyAttributeValue(icon, CFSTR("AXIsApplicationRunning"), &running);
      [icons addObject:@{
        @"title" : textAttribute(icon, kAXTitleAttribute) ?: @"",
        @"subrole" : textAttribute(icon, kAXSubroleAttribute) ?: @"",
        @"url" : textAttribute(icon, kAXURLAttribute) ?: @"",
        @"running" : @(running && CFBooleanGetValue((CFBooleanRef)running)),
      }];
      if (running) CFRelease(running);
    }
  }
  return icons;
}

static int inspect(pid_t pid) {
  NSMutableDictionary *out = [NSMutableDictionary dictionary];
  out[@"axTrusted"] = @(AXIsProcessTrusted());
  out[@"front"] = describeApp(NSWorkspace.sharedWorkspace.frontmostApplication);

  uint32_t count = 0;
  CGDirectDisplayID ids[32];
  CGGetActiveDisplayList(32, ids, &count);
  NSMutableArray *displays = [NSMutableArray array];
  for (uint32_t i = 0; i < count; i++) {
    CGRect r = CGDisplayBounds(ids[i]);
    [displays addObject:@{ @"x" : @(r.origin.x), @"y" : @(r.origin.y), @"width" : @(r.size.width), @"height" : @(r.size.height) }];
  }
  out[@"displays"] = displays;

  NSMutableArray *windows = [NSMutableArray array];
  NSArray *all = (__bridge_transfer NSArray *)CGWindowListCopyWindowInfo(kCGWindowListOptionAll, kCGNullWindowID);
  for (NSDictionary *w in all) {
    if ([w[(id)kCGWindowOwnerPID] intValue] != pid) continue;
    CGRect b = CGRectZero;
    CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)w[(id)kCGWindowBounds], &b);
    [windows addObject:@{
      @"layer" : w[(id)kCGWindowLayer] ?: @0,
      @"onscreen" : @([w[(id)kCGWindowIsOnscreen] boolValue]),
      @"alpha" : w[(id)kCGWindowAlpha] ?: @0,
      @"x" : @(b.origin.x), @"y" : @(b.origin.y), @"width" : @(b.size.width), @"height" : @(b.size.height),
    }];
  }
  out[@"windows"] = windows;

  NSRunningApplication *app = [NSRunningApplication runningApplicationWithProcessIdentifier:pid];
  out[@"app"] = describeApp(app);
  NSString *policy = @"none";
  if (app) {
    switch (app.activationPolicy) {
      case NSApplicationActivationPolicyRegular: policy = @"regular"; break;
      case NSApplicationActivationPolicyAccessory: policy = @"accessory"; break;
      case NSApplicationActivationPolicyProhibited: policy = @"prohibited"; break;
      default: policy = @"unknown";
    }
  }
  out[@"policy"] = policy;

  NSMutableArray *regular = [NSMutableArray array];
  for (NSRunningApplication *a in NSWorkspace.sharedWorkspace.runningApplications) {
    if (a.activationPolicy == NSApplicationActivationPolicyRegular) [regular addObject:describeApp(a)];
  }
  out[@"regularApps"] = regular;
  NSArray *icons = dockIcons();
  out[@"dock"] = icons ?: (id)[NSNull null];
  emit(out);
  return 0;
}

int main(int argc, char **argv) {
  @autoreleasepool {
    if (argc >= 3 && strcmp(argv[1], "watch") == 0) return watch([NSString stringWithUTF8String:argv[2]]);
    if (argc >= 3 && strcmp(argv[1], "inspect") == 0) return inspect((pid_t)atoi(argv[2]));
    fprintf(stderr, "usage: screen-probe watch <binary> | screen-probe inspect <pid>\n");
    return 2;
  }
}
