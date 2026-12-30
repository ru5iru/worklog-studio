/* Prepared issue/read fixtures. No provider fetch, date calculation or durable cache. */
window.prototypeIssueFixtures={
 accounts:{work:{label:'Work Jira',email:'work@example.invalid',site:'team-a.example.invalid'},personal:{label:'Personal Jira',email:'personal@example.invalid',site:'team-b.example.invalid'}},
 issues:{
  work:[{key:'EX-42',title:'Review the worklog interface',status:'In progress',priority:'High',due:'31 Dec 2026',spent:'2 h',estimate:'4 h',remaining:'2 h'},{key:'EX-58',title:'Prepare the local workspace handoff',status:'To do',priority:'Medium',due:'4 Jan 2027',spent:'30 min',estimate:'3 h',remaining:'2 h 30 min'}],
  personal:[{key:'EX-42',title:'Plan a personal learning session',status:'To do',priority:'Medium',due:'2 Jan 2027',spent:'1 h',estimate:'2 h',remaining:'1 h'},{key:'PN-7',title:'Review the monthly personal notes',status:'Done',priority:'Low',due:'No due date',spent:'45 min',estimate:'Not set',remaining:'Not set'}]
 },
 lookup:{work:{key:'EX-99',title:'A directly found issue outside Assigned',status:'In progress',priority:'Medium',due:'5 Jan 2027',spent:'No history loaded',estimate:'Not set',remaining:'Not set'},personal:{key:'EX-99',title:'A personal issue found by key',status:'To do',priority:'Low',due:'No due date',spent:'No history loaded',estimate:'Not set',remaining:'Not set'}},
 notes:{'work|EX-42':'Review the local workspace before the next planning session.','personal|EX-42':'Keep personal learning notes separate from the work account.'},
 worklogs:[{id:'sample-a',author:'You',editable:true,start:'29 Dec 2026, 09:30 Asia/Colombo (UTC+05:30)',duration:'45 min',description:'Reviewed the wireframes'},{id:'sample-b',author:'Another user',editable:false,start:'29 Dec 2026, 11:00 Asia/Colombo (UTC+05:30)',duration:'30 min',description:'Shared review feedback'}]
};
