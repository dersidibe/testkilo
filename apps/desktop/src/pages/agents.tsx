'use client';

import { Bot, Plus, Search, Filter, Zap, Cpu, Activity, Settings, Play, Pause, Edit, Trash2, MoreHorizontal } from 'lucide-react';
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

export function Agents() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold tracking-tight flex items-center gap-2">
            <Bot className="h-8 w-8" />
            AI Agents
          </h1>
          <p className="text-muted-foreground">Configure and manage your AI assistants</p>
        </div>
        <Button>
          <Plus className="h-4 w-4 mr-2" />
          Create Agent
        </Button>
      </div>

      <Card>
        <CardHeader>
          <div className="flex flex-wrap items-center justify-between gap-4">
            <CardTitle>Your Agents</CardTitle>
            <div className="flex items-center gap-2">
              <Input placeholder="Search agents..." className="w-64" />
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
              { name: 'Code Reviewer', role: 'Reviewer', model: 'GPT-4', status: 'enabled', runs: 142, tools: ['git', 'lint', 'test'] },
              { name: 'Research Assistant', role: 'Researcher', model: 'GPT-4', status: 'enabled', runs: 89, tools: ['web', 'search', 'summarize'] },
              { name: 'Task Planner', role: 'Planner', model: 'GPT-3.5', status: 'enabled', runs: 234, tools: ['tasks', 'calendar', 'estimate'] },
              { name: 'Documentation Writer', role: 'Writer', model: 'GPT-4', status: 'disabled', runs: 56, tools: ['docs', 'format', 'publish'] },
              { name: 'Data Analyst', role: 'Analyst', model: 'GPT-4', status: 'enabled', runs: 78, tools: ['sql', 'charts', 'export'] },
              { name: 'Release Manager', role: 'Coordinator', model: 'GPT-4', status: 'enabled', runs: 23, tools: ['deploy', 'notify', 'rollback'] },
            ].map((agent, index) => (
              <Card key={index}>
                <CardContent className="p-6">
                  <div className="flex items-start justify-between">
                    <div className="flex items-center gap-3">
                      <div className="h-12 w-12 rounded-xl bg-primary/10 flex items-center justify-center">
                        <Bot className="h-6 w-6 text-primary" />
                      </div>
                      <div>
                        <h3 className="font-semibold text-lg">{agent.name}</h3>
                        <p className="text-sm text-muted-foreground">{agent.role}</p>
                      </div>
                    </div>
                    <span className={cn(
                      'px-2 py-1 text-xs rounded-full',
                      agent.status === 'enabled' ? 'bg-green-100 text-green-700' : 'bg-gray-100 text-gray-700'
                    )}>
                      {agent.status}
                    </span>
                  </div>
                  <div className="mt-4 flex items-center gap-3 text-sm text-muted-foreground">
                    <span className="flex items-center gap-1">
                      <Cpu className="h-3 w-3" />
                      {agent.model}
                    </span>
                    <span className="flex items-center gap-1">
                      <Activity className="h-3 w-3" />
                      {agent.runs} runs
                    </span>
                  </div>
                  <div className="mt-4 flex flex-wrap gap-1">
                    {agent.tools.map((tool) => (
                      <span key={tool} className="px-2 py-0.5 text-xs rounded bg-muted text-muted-foreground">{tool}</span>
                    ))}
                  </div>
                  <div className="mt-4 flex items-center justify-end gap-2">
                    <Button variant="outline" size="sm" className="flex-1">
                      <Play className="h-4 w-4 mr-2" />
                      Run
                    </Button>
                    <Button variant="ghost" size="icon"><Settings className="h-4 w-4" /></Button>
                    <DropdownMenu>
                      <DropdownMenuTrigger asChild>
                        <Button variant="ghost" size="icon"><MoreHorizontal className="h-4 w-4" /></Button>
                      </DropdownMenuTrigger>
                      <DropdownMenuContent align="end">
                        <DropdownMenuItem>Edit</DropdownMenuItem>
                        <DropdownMenuItem>Duplicate</DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem className="text-destructive">Delete</DropdownMenuItem>
                      </DropdownMenuContent>
                    </DropdownMenu>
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