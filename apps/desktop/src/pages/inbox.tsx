'use client';

import { Inbox as InboxIcon, Plus, Filter, Search, Settings } from 'lucide-react';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

export function Inbox() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold tracking-tight flex items-center gap-2">
            <InboxIcon className="h-8 w-8" />
            Inbox
          </h1>
          <p className="text-muted-foreground">Capture tasks, ideas, and notes quickly</p>
        </div>
        <Button>
          <Plus className="h-4 w-4 mr-2" />
          Capture
        </Button>
      </div>

      <Card>
        <CardHeader>
          <CardTitle>Your Inbox</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="space-y-4">
            <div className="flex gap-2">
              <Input placeholder="Search inbox..." className="flex-1 max-w-md" />
              <Button variant="outline"><Filter className="h-4 w-4" /></Button>
              <Button variant="outline"><Settings className="h-4 w-4" /></Button>
            </div>
            <div className="text-center py-12 text-muted-foreground">
              <InboxIcon className="h-12 w-12 mx-auto mb-4 opacity-50" />
              <p className="text-lg">Your inbox is empty</p>
              <p className="text-sm">Click "Capture" to add your first item</p>
            </div>
          </div>
        </CardContent>
      </Card>
    </div>
  );
}