'use client';

import { ListTodo, Plus, Search, Filter, Columns, List, Calendar, Flag, Clock } from 'lucide-react';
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

const columns = [
  { id: 'inbox', title: 'Inbox', count: 5 },
  { id: 'todo', title: 'To Do', count: 12 },
  { id: 'in_progress', title: 'In Progress', count: 8 },
  { id: 'in_review', title: 'In Review', count: 3 },
  { id: 'done', title: 'Done', count: 45 },
];

const tasks = [
  { id: 1, title: 'Design new dashboard UI', priority: 'high', assignee: 'John', tags: ['design', 'frontend'] },
  { id: 2, title: 'Implement authentication API', priority: 'high', assignee: 'Sarah', tags: ['backend', 'security'] },
  { id: 3, title: 'Write unit tests for payment module', priority: 'medium', assignee: 'Mike', tags: ['testing', 'backend'] },
  { id: 4, title: 'Update documentation', priority: 'low', assignee: 'Emily', tags: ['docs'] },
  { id: 5, title: 'Fix memory leak in data processor', priority: 'critical', assignee: 'Alex', tags: ['bug', 'performance'] },
];

export function Tasks() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold tracking-tight flex items-center gap-2">
            <ListTodo className="h-8 w-8" />
            Tasks
          </h1>
          <p className="text-muted-foreground">Manage and track your work</p>
        </div>
        <div className="flex gap-2">
          <Button variant="outline"><Filter className="h-4 w-4 mr-2" /> Filters</Button>
          <Button><Plus className="h-4 w-4 mr-2" /> New Task</Button>
        </div>
      </div>

      <div className="flex gap-4 overflow-x-auto pb-4">
        {columns.map((column) => (
          <Card key={column.id} className="min-w-[300px] max-w-[300px] flex flex-col">
            <CardHeader className="pb-2">
              <div className="flex items-center justify-between">
                <CardTitle className="text-sm font-medium">{column.title}</CardTitle>
                <span className="px-2 py-0.5 text-xs rounded-full bg-muted text-muted-foreground">{column.count}</span>
              </div>
            </CardHeader>
            <CardContent className="flex-1 p-0">
              <div className="p-3 space-y-3 min-h-[400px]">
                {tasks.map((task) => (
                  <div
                    key={task.id}
                    className={cn(
                      'p-3 rounded-lg border bg-card hover:shadow-md transition-shadow cursor-pointer',
                      task.priority === 'critical' && 'border-l-4 border-l-red-500',
                      task.priority === 'high' && 'border-l-4 border-l-orange-500'
                    )}
                  >
                    <div className="flex items-start justify-between gap-2">
                      <div className="flex-1 min-w-0">
                        <h4 className="font-medium text-sm">{task.title}</h4>
                        <div className="flex items-center gap-2 mt-1">
                          {task.tags.map((tag) => (
                            <span key={tag} className="px-1.5 py-0.5 text-xs rounded bg-muted text-muted-foreground">{tag}</span>
                          ))}
                        </div>
                      </div>
                      <DropdownMenu>
                        <DropdownMenuTrigger asChild>
                          <Button variant="ghost" size="icon" className="h-6 w-6 p-0">
                            <span className="text-muted-foreground hover:text-foreground">⋮</span>
                          </Button>
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align="end">
                          <DropdownMenuItem>Edit</DropdownMenuItem>
                          <DropdownMenuItem>Duplicate</DropdownMenuItem>
                          <DropdownMenuSeparator />
                          <DropdownMenuItem className="text-destructive">Delete</DropdownMenuItem>
                        </DropdownMenuContent>
                      </DropdownMenu>
                    </div>
                    <div className="flex items-center justify-between mt-2 pt-2 border-t">
                      <span className={cn(
                        'px-1.5 py-0.5 text-xs rounded',
                        task.priority === 'critical' && 'bg-red-100 text-red-700',
                        task.priority === 'high' && 'bg-orange-100 text-orange-700',
                        task.priority === 'medium' && 'bg-yellow-100 text-yellow-700',
                        task.priority === 'low' && 'bg-green-100 text-green-700'
                      )}>
                        {task.priority}
                      </span>
                      <span className="text-xs text-muted-foreground flex items-center gap-1">
                        <Flag className="h-3 w-3" />
                        {task.assignee}
                      </span>
                    </div>
                  </div>
                ))}
                <Button variant="ghost" size="sm" className="w-full justify-start">
                  <Plus className="h-4 w-4 mr-2" /> Add task
                </Button>
              </div>
            </CardContent>
          </Card>
        ))}
      </div>
    </div>
  );
}