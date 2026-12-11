'use client';

import { Activity as ActivityIcon, Search, Filter, Clock, User, Bell, MessageSquare, FileText, FolderKanban, ListTodo, Bot, GitBranch } from 'lucide-react';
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
import { cn } from '@/utils/cn';
import { formatDistanceToNow } from 'date-fns';

const activities = [
  { type: 'task', action: 'created', title: 'Design new dashboard UI', project: 'Website Redesign', user: 'John Doe', time: new Date(Date.now() - 1000 * 60 * 30) },
  { type: 'task', action: 'completed', title: 'Implement authentication API', project: 'API Migration', user: 'Sarah Smith', time: new Date(Date.now() - 1000 * 60 * 60 * 2) },
  { type: 'document', action: 'updated', title: 'Architecture Decision Log', project: 'System Design', user: 'Mike Johnson', time: new Date(Date.now() - 1000 * 60 * 60 * 4) },
  { type: 'project', action: 'created', title: 'Mobile App v2', project: '', user: 'Emily Davis', time: new Date(Date.now() - 1000 * 60 * 60 * 24) },
  { type: 'agent', action: 'executed', title: 'Code Reviewer completed review', project: 'Backend Refactor', user: 'System', time: new Date(Date.now() - 1000 * 60 * 60 * 24) },
  { type: 'workflow', action: 'completed', title: 'Weekly Report Generation', project: 'Reporting', user: 'System', time: new Date(Date.now() - 1000 * 60 * 60 * 48) },
  { type: 'task', action: 'assigned', title: 'Fix memory leak in data processor', project: 'Performance Optimization', user: 'Alex Wilson', time: new Date(Date.now() - 1000 * 60 * 60 * 72) },
  { type: 'comment', action: 'added', title: 'Comment on "API Design Specification"', project: 'API Migration', user: 'Sarah Smith', time: new Date(Date.now() - 1000 * 60 * 60 * 96) },
];

export function Activity() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold tracking-tight flex items-center gap-2">
            <ActivityIcon className="h-8 w-8" />
            Activity
          </h1>
          <p className="text-muted-foreground">Track all activity across your workspaces</p>
        </div>
        <div className="flex items-center gap-2">
          <Input placeholder="Search activity..." className="w-64" />
          <Select>
            <SelectTrigger className="w-[150px]"><SelectValue placeholder="All types" /></SelectTrigger>
            <SelectContent>
              <SelectItem value="all">All Types</SelectItem>
              <SelectItem value="task">Tasks</SelectItem>
              <SelectItem value="document">Documents</SelectItem>
              <SelectItem value="project">Projects</SelectItem>
              <SelectItem value="agent">Agents</SelectItem>
              <SelectItem value="workflow">Workflows</SelectItem>
            </SelectContent>
          </Select>
        </div>
      </div>

      <Card>
        <CardHeader>
          <CardTitle>Recent Activity</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="space-y-4">
            {activities.map((activity, index) => (
              <div key={index} className="flex items-start gap-4 p-4 rounded-lg border hover:bg-accent/50 transition-colors">
                <div
                  className={cn(
                    'h-10 w-10 rounded-lg flex items-center justify-center flex-shrink-0',
                    activity.type === 'task' && 'bg-blue-100 text-blue-600 dark:bg-blue-900/30 dark:text-blue-400',
                    activity.type === 'document' && 'bg-green-100 text-green-600 dark:bg-green-900/30 dark:text-green-400',
                    activity.type === 'project' && 'bg-purple-100 text-purple-600 dark:bg-purple-900/30 dark:text-purple-400',
                    activity.type === 'agent' && 'bg-orange-100 text-orange-600 dark:bg-orange-900/30 dark:text-orange-400',
                    activity.type === 'workflow' && 'bg-cyan-100 text-cyan-600 dark:bg-cyan-900/30 dark:text-cyan-400',
                    activity.type === 'comment' && 'bg-pink-100 text-pink-600 dark:bg-pink-900/30 dark:text-pink-400',
                  )}
                >
                  {activity.type === 'task' && <ListTodo className="h-5 w-5" />}
                  {activity.type === 'document' && <FileText className="h-5 w-5" />}
                  {activity.type === 'project' && <FolderKanban className="h-5 w-5" />}
                  {activity.type === 'agent' && <Bot className="h-5 w-5" />}
                  {activity.type === 'workflow' && <GitBranch className="h-5 w-5" />}
                  {activity.type === 'comment' && <MessageSquare className="h-5 w-5" />}
                </div>
                <div className="flex-1 min-w-0">
                  <div className="flex items-center gap-2 flex-wrap">
                    <span className="font-medium">{activity.user}</span>
                    <span className="text-muted-foreground">{activity.action}</span>
                    <span className="font-medium text-foreground">{activity.title}</span>
                    {activity.project && (
                      <>
                        <span className="text-muted-foreground">in</span>
                        <span className="font-medium text-primary">{activity.project}</span>
                      </>
                    )}
                  </div>
                  <p className="text-sm text-muted-foreground mt-1">
                    {formatDistanceToNow(activity.time, { addSuffix: true })}
                  </p>
                </div>
                <div className="flex items-center gap-2 text-sm text-muted-foreground">
                  <Clock className="h-4 w-4" />
                  <span>{formatDistanceToNow(activity.time, { addSuffix: true })}</span>
                </div>
              </div>
            ))}
          </div>
        </CardContent>
      </Card>
    </div>
  );
}