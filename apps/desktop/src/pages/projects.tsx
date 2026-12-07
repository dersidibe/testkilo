'use client';

import { FolderKanban, Plus, Search, Filter, Columns, List, Calendar } from 'lucide-react';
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

export function Projects() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold tracking-tight flex items-center gap-2">
            <FolderKanban className="h-8 w-8" />
            Projects
          </h1>
          <p className="text-muted-foreground">Organize and track your projects</p>
        </div>
        <Button>
          <Plus className="h-4 w-4 mr-2" />
          New Project
        </Button>
      </div>

      <Card>
        <CardHeader>
          <div className="flex flex-wrap items-center justify-between gap-4">
            <CardTitle>All Projects</CardTitle>
            <div className="flex items-center gap-2">
              <Input placeholder="Search projects..." className="w-64" />
              <Select>
                <SelectTrigger className="w-[180px]"><SelectValue placeholder="All status" /></SelectTrigger>
                <SelectContent>
                  <SelectItem value="all">All Status</SelectItem>
                  <SelectItem value="planning">Planning</SelectItem>
                  <SelectItem value="active">Active</SelectItem>
                  <SelectItem value="on_hold">On Hold</SelectItem>
                  <SelectItem value="completed">Completed</SelectItem>
                </SelectContent>
              </Select>
              <Button variant="outline" size="icon"><Filter className="h-4 w-4" /></Button>
              <Button variant="outline" size="icon"><Columns className="h-4 w-4" /></Button>
              <Button variant="outline" size="icon"><List className="h-4 w-4" /></Button>
              <Button variant="outline" size="icon"><Calendar className="h-4 w-4" /></Button>
            </div>
          </div>
        </CardHeader>
        <CardContent>
          <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
            {[
              { name: 'Website Redesign', status: 'active', progress: 65, tasks: 24, due: '2024-02-15' },
              { name: 'Mobile App v2', status: 'planning', progress: 10, tasks: 12, due: '2024-03-01' },
              { name: 'API Migration', status: 'active', progress: 80, tasks: 45, due: '2024-01-30' },
              { name: 'Security Audit', status: 'on_hold', progress: 30, tasks: 18, due: '2024-02-28' },
              { name: 'Documentation Update', status: 'completed', progress: 100, tasks: 8, due: '2024-01-15' },
              { name: 'Performance Optimization', status: 'active', progress: 45, tasks: 32, due: '2024-03-15' },
            ].map((project, index) => (
              <Card key={index}>
                <CardContent className="p-6">
                  <div className="flex items-start justify-between">
                    <div className="flex-1">
                      <h3 className="font-semibold text-lg">{project.name}</h3>
                      <p className="text-sm text-muted-foreground mt-1">Project description would go here...</p>
                    </div>
                    <span
                      className={`px-2 py-1 text-xs rounded-full ${
                        project.status === 'active' ? 'bg-green-100 text-green-700' :
                        project.status === 'planning' ? 'bg-blue-100 text-blue-700' :
                        project.status === 'on_hold' ? 'bg-yellow-100 text-yellow-700' :
                        'bg-gray-100 text-gray-700'
                      }`}
                    >
                      {project.status}
                    </span>
                  </div>
                  <div className="mt-4">
                    <div className="flex items-center justify-between text-sm mb-1">
                      <span>Progress</span>
                      <span className="font-medium">{project.progress}%</span>
                    </div>
                    <div className="h-2 bg-muted rounded-full overflow-hidden">
                      <div
                        className="h-full bg-primary rounded-full transition-all"
                        style={{ width: `${project.progress}%` }}
                      />
                    </div>
                  </div>
                  <div className="mt-4 flex items-center justify-between text-sm text-muted-foreground">
                    <span>{project.tasks} tasks</span>
                    <span>Due: {project.due}</span>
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