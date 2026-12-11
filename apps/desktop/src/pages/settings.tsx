'use client';

import { Settings as SettingsIcon, User, Palette, Globe, Bell, Keyboard, Shield, Database, Info, Moon, Sun, Monitor } from 'lucide-react';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { Switch } from '@/components/ui/switch';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Label } from '@/components/ui/label';
import { useTheme } from 'next-themes';
import { cn } from '@/utils/cn';

export function Settings() {
  const { theme, setTheme } = useTheme();

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-3xl font-bold tracking-tight flex items-center gap-2">
          <SettingsIcon className="h-8 w-8" />
          Settings
        </h1>
        <p className="text-muted-foreground">Manage your preferences and configuration</p>
      </div>

      <Tabs defaultValue="appearance" className="w-full">
        <TabsList className="grid w-full grid-cols-7">
          <TabsTrigger value="appearance"><Palette className="h-4 w-4 mr-2" />Appearance</TabsTrigger>
          <TabsTrigger value="editor"><Keyboard className="h-4 w-4 mr-2" />Editor</TabsTrigger>
          <TabsTrigger value="notifications"><Bell className="h-4 w-4 mr-2" />Notifications</TabsTrigger>
          <TabsTrigger value="keyboard"><Keyboard className="h-4 w-4 mr-2" />Keyboard</TabsTrigger>
          <TabsTrigger value="privacy"><Shield className="h-4 w-4 mr-2" />Privacy</TabsTrigger>
          <TabsTrigger value="data"><Database className="h-4 w-4 mr-2" />Data</TabsTrigger>
          <TabsTrigger value="about"><Info className="h-4 w-4 mr-2" />About</TabsTrigger>
        </TabsList>

        <TabsContent value="appearance" className="space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>Theme</CardTitle>
            </CardHeader>
            <CardContent className="space-y-4">
              <div className="grid grid-cols-3 gap-4">
                {[
                  { value: 'light', label: 'Light', icon: Sun, description: 'Always use light mode' },
                  { value: 'dark', label: 'Dark', icon: Moon, description: 'Always use dark mode' },
                  { value: 'system', label: 'System', icon: Monitor, description: 'Match system preference' },
                ].map((option) => (
                  <button
                    key={option.value}
                    onClick={() => setTheme(option.value)}
                    className={cn(
                      'relative p-4 rounded-lg border-2 transition-all',
                      theme === option.value
                        ? 'border-primary bg-primary/5'
                        : 'border-border hover:border-primary/50'
                    )}
                  >
                    <div className="flex items-center justify-center gap-2 mb-2">
                      <option.icon className="h-5 w-5" />
                      <span className="font-medium">{option.label}</span>
                    </div>
                    <p className="text-sm text-muted-foreground text-center">{option.description}</p>
                    {theme === option.value && (
                      <div className="absolute -top-2 -right-2 h-5 w-5 rounded-full bg-primary text-primary-foreground flex items-center justify-center text-xs">
                        ✓
                      </div>
                    )}
                  </button>
                ))}
              </div>
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle>Language</CardTitle>
            </CardHeader>
            <CardContent>
              <Select>
                <SelectTrigger className="w-[200px]"><SelectValue placeholder="Select language" /></SelectTrigger>
                <SelectContent>
                  <SelectItem value="en">English</SelectItem>
                  <SelectItem value="es">Spanish</SelectItem>
                  <SelectItem value="fr">French</SelectItem>
                  <SelectItem value="de">German</SelectItem>
                  <SelectItem value="ja">Japanese</SelectItem>
                  <SelectItem value="zh">Chinese</SelectItem>
                  <SelectItem value="ko">Korean</SelectItem>
                  <SelectItem value="pt">Portuguese</SelectItem>
                  <SelectItem value="ru">Russian</SelectItem>
                  <SelectItem value="it">Italian</SelectItem>
                </SelectContent>
              </Select>
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle>Density</CardTitle>
            </CardHeader>
            <CardContent>
              <div className="flex items-center gap-4">
                <Label>
                  <input type="radio" name="density" className="sr-only" defaultChecked />
                  <span className="flex items-center gap-2 cursor-pointer">
                    <span className="h-2 w-2 rounded-full border-2 border-primary" />
                    <span>Comfortable</span>
                  </span>
                </Label>
                <Label>
                  <input type="radio" name="density" className="sr-only" />
                  <span className="flex items-center gap-2 cursor-pointer">
                    <span className="h-2 w-2 rounded-full border-2 border-primary" />
                    <span>Compact</span>
                  </span>
                </Label>
              </div>
            </CardContent>
          </Card>
        </TabsContent>

        <TabsContent value="editor" className="space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>Editor Preferences</CardTitle>
            </CardHeader>
            <CardContent className="space-y-4">
              <div className="grid grid-cols-2 gap-4">
                <div className="space-y-2">
                  <Label htmlFor="font-size">Font Size</Label>
                  <Input id="font-size" type="number" defaultValue="14" min="10" max="24" />
                </div>
                <div className="space-y-2">
                  <Label htmlFor="font-family">Font Family</Label>
                  <Select>
                    <SelectTrigger><SelectValue placeholder="Select font" /></SelectTrigger>
                    <SelectContent>
                      <SelectItem value="jetbrains">JetBrains Mono</SelectItem>
                      <SelectItem value="fira">Fira Code</SelectItem>
                      <SelectItem value="source">Source Code Pro</SelectItem>
                      <SelectItem value="monospace">System Monospace</SelectItem>
                    </SelectContent>
                  </Select>
                </div>
                <div className="space-y-2">
                  <Label htmlFor="tab-size">Tab Size</Label>
                  <Input id="tab-size" type="number" defaultValue="2" min="1" max="8" />
                </div>
                <div className="space-y-2">
                  <Label htmlFor="line-height">Line Height</Label>
                  <Input id="line-height" type="number" defaultValue="1.6" min="1" max="3" step="0.1" />
                </div>
              </div>
              <div className="flex flex-wrap gap-4">
                <Label className="flex items-center gap-2 cursor-pointer">
                  <Switch defaultChecked /> Word Wrap
                </Label>
                <Label className="flex items-center gap-2 cursor-pointer">
                  <Switch defaultChecked /> Line Numbers
                </Label>
                <Label className="flex items-center gap-2 cursor-pointer">
                  <Switch defaultChecked /> Minimap
                </Label>
                <Label className="flex items-center gap-2 cursor-pointer">
                  <Switch defaultChecked /> Auto Indent
                </Label>
                <Label className="flex items-center gap-2 cursor-pointer">
                  <Switch /> Format on Save
                </Label>
                <Label className="flex items-center gap-2 cursor-pointer">
                  <Switch /> Lint on Save
                </Label>
              </div>
            </CardContent>
          </Card>
        </TabsContent>

        <TabsContent value="notifications" className="space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>Notification Channels</CardTitle>
            </CardHeader>
            <CardContent className="space-y-4">
              <div className="flex items-center justify-between">
                <div>
                  <p className="font-medium">Email Notifications</p>
                  <p className="text-sm text-muted-foreground">Receive notifications via email</p>
                </div>
                <Switch defaultChecked />
              </div>
              <div className="flex items-center justify-between">
                <div>
                  <p className="font-medium">Push Notifications</p>
                  <p className="text-sm text-muted-foreground">Receive push notifications</p>
                </div>
                <Switch defaultChecked />
              </div>
              <div className="flex items-center justify-between">
                <div>
                  <p className="font-medium">In-App Notifications</p>
                  <p className="text-sm text-muted-foreground">Show notifications in the app</p>
                </div>
                <Switch defaultChecked />
              </div>
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle>Notification Triggers</CardTitle>
            </CardHeader>
            <CardContent className="space-y-4">
              {[
                'Task assigned to me',
                'Task updated',
                'Task commented on',
                'Mentioned in comment',
                'Project updated',
                'Workflow events',
                'Agent events',
              ].map((trigger, index) => (
                <div key={index} className="flex items-center justify-between">
                  <p>{trigger}</p>
                  <Switch defaultChecked />
                </div>
              ))}
            </CardContent>
          </Card>

          <Card>
            <CardHeader>
              <CardTitle>Digests</CardTitle>
            </CardHeader>
            <CardContent className="space-y-4">
              <div className="flex items-center justify-between">
                <div>
                  <p className="font-medium">Daily Digest</p>
                  <p className="text-sm text-muted-foreground">Receive a summary of daily activity</p>
                </div>
                <Switch />
              </div>
              <div className="flex items-center justify-between">
                <div>
                  <p className="font-medium">Weekly Digest</p>
                  <p className="text-sm text-muted-foreground">Receive a weekly summary</p>
                </div>
                <Switch defaultChecked />
              </div>
            </CardContent>
          </Card>
        </TabsContent>

        <TabsContent value="keyboard" className="space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>Keyboard Shortcuts</CardTitle>
            </CardHeader>
            <CardContent>
              <div className="space-y-3">
                {[
                  { action: 'Global Search', shortcut: '⌘K' },
                  { action: 'New Task', shortcut: '⌘N' },
                  { action: 'New Project', shortcut: '⌘⇧N' },
                  { action: 'Command Palette', shortcut: '⌘⇧P' },
                  { action: 'Toggle Sidebar', shortcut: '⌘\\' },
                  { action: 'Focus Search', shortcut: '⌘K' },
                  { action: 'Quick Switch', shortcut: '⌘⇧K' },
                  { action: 'Settings', shortcut: '⌘,' },
                ].map((item, index) => (
                  <div key={index} className="flex items-center justify-between p-3 rounded-lg border">
                    <span className="font-medium">{item.action}</span>
                    <kbd className="px-2 py-1 bg-muted rounded text-sm font-mono">{item.shortcut}</kbd>
                  </div>
                ))}
              </div>
            </CardContent>
          </Card>
        </TabsContent>

        <TabsContent value="privacy" className="space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>Privacy & Security</CardTitle>
            </CardHeader>
            <CardContent className="space-y-4">
              <div className="flex items-center justify-between">
                <div>
                  <p className="font-medium">Analytics</p>
                  <p className="text-sm text-muted-foreground">Help improve KoreOS by sharing anonymous usage data</p>
                </div>
                <Switch />
              </div>
              <div className="flex items-center justify-between">
                <div>
                  <p className="font-medium">Crash Reporting</p>
                  <p className="text-sm text-muted-foreground">Automatically send crash reports</p>
                </div>
                <Switch defaultChecked />
              </div>
            </CardContent>
          </Card>
        </TabsContent>

        <TabsContent value="data" className="space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>Data Management</CardTitle>
            </CardHeader>
            <CardContent className="space-y-4">
              <div className="flex flex-wrap gap-4">
                <Button variant="outline">Export Data</Button>
                <Button variant="outline">Import Data</Button>
                <Button variant="outline">Create Backup</Button>
              </div>
              <div className="p-4 bg-muted rounded-lg">
                <p className="text-sm text-muted-foreground">
                  Your data is stored locally on your device. Use the buttons above to manage your data.
                </p>
              </div>
            </CardContent>
          </Card>
        </TabsContent>

        <TabsContent value="about" className="space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>About KoreOS</CardTitle>
            </CardHeader>
            <CardContent className="space-y-4">
              <div className="flex items-center gap-4">
                <div className="h-16 w-16 rounded-xl bg-primary flex items-center justify-center">
                  <span className="text-primary-foreground font-bold text-2xl">K</span>
                </div>
                <div>
                  <h3 className="text-xl font-bold">KoreOS</h3>
                  <p className="text-muted-foreground">Version 0.1.0</p>
                  <p className="text-sm text-muted-foreground">Universal Work Operating System</p>
                </div>
              </div>
              <div className="grid grid-cols-2 gap-4 text-sm">
                <div>
                  <p className="font-medium">Build Date</p>
                  <p className="text-muted-foreground">2024-01-15</p>
                </div>
                <div>
                  <p className="font-medium">Commit</p>
                  <p className="text-muted-foreground font-mono">abc1234</p>
                </div>
                <div>
                  <p className="font-medium">Rust Version</p>
                  <p className="text-muted-foreground">1.75.0</p>
                </div>
                <div>
                  <p className="font-medium">Tauri Version</p>
                  <p className="text-muted-foreground">2.0.0</p>
                </div>
              </div>
              <div className="flex gap-4">
                <Button variant="outline">View License</Button>
                <Button variant="outline">Check Updates</Button>
              </div>
            </CardContent>
          </Card>
        </TabsContent>
      </Tabs>
    </div>
  );
}