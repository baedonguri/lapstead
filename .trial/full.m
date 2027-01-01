// What macOS does with a window that goes to full screen on a chosen display.
#import <Cocoa/Cocoa.h>
@interface CGVirtualDisplayDescriptor : NSObject
@property unsigned int vendorID, productID, serialNum, maxPixelsWide, maxPixelsHigh; @property CGSize sizeInMillimeters; @property(retain) NSString *name; @property(retain) dispatch_queue_t queue; @property(copy) void (^terminationHandler)(id, id);
@end
@interface CGVirtualDisplayMode : NSObject
- (instancetype)initWithWidth:(unsigned)w height:(unsigned)h refreshRate:(double)r;
@end
@interface CGVirtualDisplaySettings : NSObject
@property(retain) NSArray *modes; @property unsigned int hiDPI;
@end
@interface CGVirtualDisplay : NSObject
- (instancetype)initWithDescriptor:(id)d; - (BOOL)applySettings:(id)s; @property(readonly) unsigned int displayID;
@end
static id keep;
static void run(double s) { [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:s]]; }
static pid_t pid; static AXUIElementRef app, win;
static BOOL full(AXUIElementRef w) { CFTypeRef v = NULL; AXUIElementCopyAttributeValue(w, CFSTR("AXFullScreen"), &v); return v == kCFBooleanTrue; }
static CGRect frame(AXUIElementRef w) { CFTypeRef p = NULL, s = NULL; CGRect r = {{-1,-1},{-1,-1}};
  if (AXUIElementCopyAttributeValue(w, kAXPositionAttribute, &p) == 0) AXValueGetValue(p, kAXValueCGPointType, &r.origin);
  if (AXUIElementCopyAttributeValue(w, kAXSizeAttribute, &s) == 0) AXValueGetValue(s, kAXValueCGSizeType, &r.size); return r; }
static CFIndex listed(void) { CFTypeRef v = NULL; if (AXUIElementCopyAttributeValue(app, kAXWindowsAttribute, &v) || !v) return -1; return CFArrayGetCount(v); }
static void say(const char *what) { CGRect r = frame(win); char here = '?'; uint32_t n = 0; CGDirectDisplayID ids[8]; CGGetActiveDisplayList(8, ids, &n);
  for (uint32_t i = 0; i < n; i++) if (CGRectContainsPoint(CGDisplayBounds(ids[i]), CGPointMake(CGRectGetMidX(r), CGRectGetMidY(r)))) here = '0' + i;
  printf("%-44s full %d display %c frame %.0f %.0f %.0fx%.0f listed %ld front %s\n", what, full(win), here, r.origin.x, r.origin.y, r.size.width, r.size.height, listed(), [[[NSWorkspace sharedWorkspace] frontmostApplication] localizedName].UTF8String); fflush(stdout); }
static int set(BOOL on) { return AXUIElementSetAttributeValue(win, CFSTR("AXFullScreen"), on ? kCFBooleanTrue : kCFBooleanFalse); }
static int move(CGFloat x, CGFloat y) { CGPoint p = {x, y}; AXValueRef v = AXValueCreate(kAXValueCGPointType, &p); return AXUIElementSetAttributeValue(win, kAXPositionAttribute, v); }
static void settle(const char *what, BOOL want) { double t = 0; while (full(win) != want && t < 5) { run(.05); t += .05; } printf("   %s: reported after %.2f s\n", what, t); CGRect a = frame(win); double q = 0; int same = 0; while (same < 10 && q < 6) { run(.05); q += .05; CGRect b = frame(win); same = CGRectEqualToRect(a, b) ? same + 1 : 0; a = b; } printf("   frame rests after another %.2f s\n", q - .5); }
int main(int argc, char **argv) { @autoreleasepool {
  [NSApplication sharedApplication];
  printf("trusted %d\n", AXIsProcessTrusted());
  CGVirtualDisplayDescriptor *d = [NSClassFromString(@"CGVirtualDisplayDescriptor") new];
  d.queue = dispatch_get_main_queue(); d.name = @"Second"; d.maxPixelsWide = 1600; d.maxPixelsHigh = 900; d.sizeInMillimeters = CGSizeMake(600, 340); d.vendorID = 0x1234; d.productID = 1; d.serialNum = 1; d.terminationHandler = ^(id a, id b) {};
  CGVirtualDisplay *v = [[NSClassFromString(@"CGVirtualDisplay") alloc] initWithDescriptor:d]; keep = [v retain];
  CGVirtualDisplaySettings *s = [NSClassFromString(@"CGVirtualDisplaySettings") new]; s.hiDPI = 0; s.modes = @[[[NSClassFromString(@"CGVirtualDisplayMode") alloc] initWithWidth:1600 height:900 refreshRate:60]];
  printf("virtual %p id %u applied %d\n", v, v.displayID, [v applySettings:s]); run(4);
  uint32_t n = 0; CGDirectDisplayID ids[8]; CGGetActiveDisplayList(8, ids, &n);
  for (uint32_t i = 0; i < n; i++) { CGRect b = CGDisplayBounds(ids[i]); printf("display %u: %.0f %.0f %.0fx%.0f\n", i, b.origin.x, b.origin.y, b.size.width, b.size.height); }
  printf("separate spaces %d\n", [NSScreen screensHaveSeparateSpaces]);
  for (NSRunningApplication *a in [[NSWorkspace sharedWorkspace] runningApplications]) if ([a.bundleIdentifier isEqual:@"com.apple.TextEdit"]) pid = a.processIdentifier;
  app = AXUIElementCreateApplication(pid); CFTypeRef w = NULL;
  for (int i = 0; i < 30 && !w; i++) { CFTypeRef l = NULL; AXUIElementCopyAttributeValue(app, kAXWindowsAttribute, &l); if (l && CFArrayGetCount(l)) w = CFRetain(CFArrayGetValueAtIndex(l, 0)); else run(2); }
  if (!w) { printf("no window\n"); return 1; } win = w;
  CGRect one = CGDisplayBounds(ids[0]), two = n > 1 ? CGDisplayBounds(ids[1]) : one;
  Boolean can = 0; AXUIElementIsAttributeSettable(win, CFSTR("AXFullScreen"), &can); printf("settable %d\n", can);
  move(one.origin.x + 100, one.origin.y + 100); run(.5); say("start on display 0");
  printf("set %d\n", set(YES)); settle("enter", YES); say("full on display 0"); system("screencapture -x shots/f1.png");
  [[NSWorkspace sharedWorkspace] launchApplication:@"Script Editor"]; run(4); say("another app in front"); 
  if (n > 1) { printf("move while full %d\n", move(two.origin.x + 100, two.origin.y + 100)); run(2); say("moved while full"); }
  printf("unset while another app is in front %d\n", set(NO)); settle("leave", NO); say("left");
  if (n > 1) {
    printf("move %d\n", move(two.origin.x + 100, two.origin.y + 100)); run(.1); say("moved to display 1");
    printf("set %d\n", set(YES)); settle("enter", YES); say("full on display 1"); system("screencapture -x shots/f2a.png shots/f2b.png");
    printf("the way a restore would do it, without rest: %d", set(NO)); double t = 0; while (full(win) && t < 5) { run(.02); t += .02; }
    printf(" %d", move(one.origin.x + 100, one.origin.y + 100)); printf(" %d\n", set(YES)); run(4); say("straight back to display 0");
    if (!full(win)) { printf("again %d\n", set(YES)); run(3); say("second try"); }
    printf("leave, wait, move %d", set(NO)); settle("leave", NO); move(two.origin.x + 100, two.origin.y + 100); run(.5); say("window on display 1"); set(YES); run(3); say("full on display 1 again");
  }
  return 0;
} }
