'use client';

import { GitBranch, Plus, Search, Filter, Play, Pause, Edit, Trash2, Zap, ArrowRight, Circle, MoreHorizontal } from 'lucide-react';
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
import {
  DropdownMenu,
  DropdownMenuTrigger,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
} from '@/components/ui/dropdown-menu';
import { cn } from '@/utils/cn';

export function Workflows() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold tracking-tight flex items-center gap-2">
            <GitBranch className="h-8 w-8" />
            Workflows
          </h1>
          <p className="text-muted-foreground">Automate your processes with visual workflows</p>
        </div>
        <Button>
          <Plus className="h-4 w-4 mr-2" />
          Create Workflow
        </Button>
      </div>

      <Card>
        <CardHeader>
          <div className="flex flex-wrap items-center justify-between gap-4">
            <CardTitle>Your Workflows</CardTitle>
            <div className="flex items-center gap-2">
              <Input placeholder="Search workflows..." className="w-64" />
              <Select>
                <SelectTrigger className="w-[150px]"><SelectValue placeholder="All status" /></SelectTrigger>
                <SelectContent>
                  <SelectItem value="all">All Status</SelectItem>
                  <SelectItem value="enabled">Enabled</SelectItem>
                  <SelectItem value="disabled">Disabled</SelectItem>
                </SelectContent>
              </Select>
            </div>
          </div>
        </CardHeader>
        <CardContent>
          <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
            {[
              { name: 'New Task Notification', trigger: 'Task Created', status: 'enabled', runs: 1247, lastRun: '5 min ago', nodes: 5 },
              { name: 'Weekly Report Generation', trigger: 'Scheduled (Mon 9AM)', status: 'enabled', runs: 52, lastRun: '2 days ago', nodes: 8 },
              { name: 'Code Review Assignment', trigger: 'PR Opened', status: 'enabled', runs: 892, lastRun: '1 hour ago', nodes: 6 },
              { name: 'Release Deployment', trigger: 'Manual', status: 'enabled', runs: 23, lastRun: '1 week ago', nodes: 12 },
              { name: 'Data Backup', trigger: 'Scheduled (Daily 2AM)', status: 'enabled', runs: 365, lastRun: '3 hours ago', nodes: 4 },
              { name: 'Onboarding Sequence', trigger: 'User Created', status: 'disabled', runs: 0, lastRun: 'Never', nodes: 7 },
            ].map((workflow, index) => (
              <Card key={index}>
                <CardContent className="p-6">
                  <div className="flex items-start justify-between">
                    <div className="flex-1">
                      <div className="flex items-center gap-2 mb-2">
                        <h3 className="font-semibold text-lg">{workflow.name}</h3>
                        <span className={cn(
                          'px-2 py-0.5 text-xs rounded-full',
                          workflow.status === 'enabled' ? 'bg-green-100 text-green-700' : 'bg-gray-100 text-gray-700'
                        )}>
                          {workflow.status}
                        </span>
                      </div>
                      <p className="text-sm text-muted-foreground mb-3">Trigger: {workflow.trigger}</p>
                      <div className="flex items-center gap-4 text-sm text-muted-foreground">
                        <span className="flex items-center gap-1">
                          <Zap className="h-3 w-3" />
                          {workflow.runs} runs
                        </span>
                        <span className="flex items-center gap-1">
                          <Circle className="h-3 w-3" />
                          {workflow.nodes} nodes
                        </span>
                        <span>Last run: {workflow.lastRun}</span>
                      </div>
                    </div>
                    <div className="flex items-center gap-2">
                      <Button variant="outline" size="sm">
                        <Play className="h-4 w-4 mr-2" />
                        Run
                      </Button>
                      <DropdownMenu>
                        <DropdownMenuTrigger asChild>
                          <Button variant="ghost" size="icon"><MoreHorizontal className="h-4 w-4" /></Button>
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align="end">
                          <DropdownMenuItem>Edit</DropdownMenuItem>
                          <DropdownMenuItem>View Runs</DropdownMenuItem>
                          <DropdownMenuSeparator />
                          <DropdownMenuItem className="text-destructive">Delete</DropdownMenuItem>
                        </DropdownMenuContent>
                      </DropdownMenu>
                    </div>
                  </div>
                </CardContent>
              </Card>
            ))}
          </div>
        </CardContent>
      </Card>
    </div>
  );
}