'use client';

import { FolderKanban, Plus, Search, Grid, List } from 'lucide-react';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

export function Workspaces() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold tracking-tight flex items-center gap-2">
            <FolderKanban className="h-8 w-8" />
            Workspaces
          </h1>
          <p className="text-muted-foreground">Manage your workspaces and collaborate with teams</p>
        </div>
        <Button>
          <Plus className="h-4 w-4 mr-2" />
          New Workspace
        </Button>
      </div>

      <Card>
        <CardHeader>
          <div className="flex items-center justify-between">
            <CardTitle>Your Workspaces</CardTitle>
            <div className="flex items-center gap-2">
              <Input placeholder="Search workspaces..." className="w-64" />
              <Button variant="outline" size="icon"><Grid className="h-4 w-4" /></Button>
              <Button variant="outline" size="icon"><List className="h-4 w-4" /></Button>
            </div>
          </div>
        </CardHeader>
        <CardContent>
          <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
            {[
              { name: 'Personal', type: 'personal', projects: 5, tasks: 23 },
              { name: 'Team Alpha', type: 'team', projects: 12, tasks: 147 },
              { name: 'Acme Corp', type: 'organization', projects: 45, tasks: 892 },
            ].map((ws, index) => (
              <Card key={index} className="hover:shadow-md transition-shadow cursor-pointer">
                <CardContent className="p-6">
                  <div className="flex items-start justify-between">
                    <div className="flex items-center gap-3">
                      <div className="h-12 w-12 rounded-xl bg-primary/10 flex items-center justify-center">
                        <FolderKanban className="h-6 w-6 text-primary" />
                      </div>
                      <div>
                        <h3 className="font-semibold text-lg">{ws.name}</h3>
                        <p className="text-sm text-muted-foreground capitalize">{ws.type}</p>
                      </div>
                    </div>
                    <span className="px-2 py-1 text-xs rounded-full bg-muted text-muted-foreground">
                      {ws.projects} projects
                    </span>
                  </div>
                  <div className="mt-4 flex items-center gap-4 text-sm text-muted-foreground">
                    <span>{ws.tasks} tasks</span>
                    <span>Updated recently</span>
                  </div>
                </CardContent>
              </Card>
            ))}
            {/* Add new workspace card */}
            <Button variant="outline" className="h-32 w-full flex flex-col items-center justify-center gap-2 border-dashed">
              <Plus className="h-8 w-8 text-muted-foreground" />
              <span className="text-muted-foreground">Create workspace</span>
            </Button>
          </div>
        </CardContent>
      </Card>
    </div>
  );
}