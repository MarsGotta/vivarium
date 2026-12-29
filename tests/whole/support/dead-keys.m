// Presses the accent key of a Spanish keyboard as macOS does. The driver of the journeys types whole letters from inside the
// page, so it never shows what happens between «´» and its vowel: the accent waits underlined, and the vowel that follows takes
// its place. Here the web view is told so with the calls the system's own text input makes (NSTextInputClient).
//
// Loaded into the debug app with DYLD_INSERT_LIBRARIES. It reads its orders from files in VIVARIUM_KEYS_DIR: `go-<n>` holds
// `accent <mark>` or `letter <plain> <accented>`, and `done-<n>` says how it ended.
#import <AppKit/AppKit.h>
#import <WebKit/WebKit.h>

@interface WKWebView (VivariumTextInput) <NSTextInputClient>
- (void)hasMarkedTextWithCompletionHandler:(void (^)(BOOL))handler;
@end

static NSString *folder;
static int next = 1;

static WKWebView *webViewIn(NSView *view) {
  if ([view isKindOfClass:[WKWebView class]]) return (WKWebView *)view;
  for (NSView *child in view.subviews) {
    WKWebView *found = webViewIn(child);
    if (found) return found;
  }
  return nil;
}

static WKWebView *mainWebView(void) {
  WKWebView *widest = nil;
  for (NSWindow *window in NSApp.windows) {
    WKWebView *found = window.contentView ? webViewIn(window.contentView) : nil;
    if (found && found.bounds.size.width > widest.bounds.size.width) widest = found;
  }
  return widest;
}

static void done(int order, NSString *how) {
  NSString *path = [folder stringByAppendingPathComponent:[NSString stringWithFormat:@"done-%d", order]];
  [how writeToFile:path atomically:YES encoding:NSUTF8StringEncoding error:nil];
}

static void follow(NSArray<NSString *> *words, int order) {
  WKWebView *view = mainWebView();
  NSRange nowhere = NSMakeRange(NSNotFound, 0);
  if (!view) return done(order, @"no web view");
  if ([words[0] isEqual:@"accent"]) {
    [view setMarkedText:words[1] selectedRange:NSMakeRange([words[1] length], 0) replacementRange:nowhere];
    return done(order, @"waiting");
  }
  // The system forgets the accent when the page takes it away from it: the vowel comes alone.
  [view hasMarkedTextWithCompletionHandler:^(BOOL waiting) {
    [view insertText:waiting ? words[2] : words[1] replacementRange:nowhere];
    done(order, waiting ? @"accented" : @"alone");
  }];
}

static void look(void) {
  NSString *path = [folder stringByAppendingPathComponent:[NSString stringWithFormat:@"go-%d", next]];
  NSString *order = [NSString stringWithContentsOfFile:path encoding:NSUTF8StringEncoding error:nil];
  if (order.length) follow([order componentsSeparatedByString:@" "], next++);
  dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 5 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{ look(); });
}

__attribute__((constructor)) static void start(void) {
  const char *dir = getenv("VIVARIUM_KEYS_DIR");
  if (!dir) return;
  folder = [[NSString alloc] initWithUTF8String:dir];
  dispatch_async(dispatch_get_main_queue(), ^{ look(); });
}
