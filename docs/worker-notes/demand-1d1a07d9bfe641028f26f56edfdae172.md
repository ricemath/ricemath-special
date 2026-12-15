I will update the release workflow to use the organisation token only in the publish step.
I will first update the workflow checks and prove they reject the current OIDC form and misplaced tokens.
I will keep changes within the workflow, its tests, and this required work record.
I will run the focused Node checks and the declared project gate without publishing or using the network.
The updated release check failed against the original OIDC workflow as expected; added job-scope and second-step token rejection cases, then applied the requested workflow change.
All 69 prerequisite Node tests passed, including both misplaced-token cases; the full offline gate passed workflow and static checks and is now running build validation.
