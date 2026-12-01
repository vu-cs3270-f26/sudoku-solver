#### CS 3270 – Programming Languages

# GitHub Actions

A description of GitHub Actions setup in the previous projects.

## Introduction

As stated on the GitHub website, GitHub Actions is a "continuous integration and continuous delivery (CI/CD) platform that allows you to automate your build, test, and deployment pipeline." In CS 3270, a GitHub Actions workflow was mainly used to confirm testing results.

|IMPORTANT|
|-------------|
| The personal access token that you are using to access your GitHub repository must have the "workflow" scope included. This scope should be included when you followed the instructions for Homework 0. To confirm this on GitHub.com, click on your avatar at the top right and select **Settings \| Developer Settings \| Personal access tokens \| Tokens (classic)**. Click on the token that you are using and make sure the **workflow** scope is checked. If it isn't, then select it and click **Update token** at the bottom of the page. You may also create a new personal access token with the "repo" and "workflow" scope checked.|

To invoke a GitHub Actions workflow, a text-based YAML file – that contains the necessary configuration for a program to be tested on GitHub.com – should be included in the repository. This YAML file should be placed in the **.github/workflows** folder of the repository. An overview of the contents of the YAML file is given below.

> You can also let GitHub assist you in configuring the YAML file. Click on the **Actions** tab in your repository and search for the programming language that you chose. You will likely want to use the workflow that has exactly the name of your Homework 7 language. It will be your responsibility that the workflow covers all the necessary tasks for the project.

## Contents of YAML file

The following is a brief explanation of the contents of the YAML files that were used in the previous projects. Writing a workflow YAML file from scratch for Homework 7 shouldn't be too hard. You will need to investigate what will be needed in the YAML file for your Homework 7 language.

### Name of workflow

Each YAML file starts with a value for `name`. For example, the name for Homework 3 was set to "Homework 3".

```yaml
name: Homework 3
```

### Event to invoke the workflow

Setting the `on` value to `push` will invoke the workflow each time a push event occurs.

```yaml
on: [push]
```

### Running a job

This is the main part of the configuration that is used to run the test cases. Under `jobs` then `build`, some additional configuration values are set. This includes the name of the job and what operating system the job will run on.

For example, in Homework 3, the name of the job is `Racket` and the job runs on `ubuntu-slim`, which is the common OS that is used. A setting is included to stop the job in the unlikely event of an infinite loop or infinite recursion.

```yaml
jobs:

  build:

    name: Racket
    runs-on: ubuntu-slim
    timeout-minutes: 20
```

The remaining configuration settings are the *steps* that will be executed for the job. In the previous projects, the steps consist of three main tasks:

* Cloning the repository
* Including the necessary compiler/interpreter
* Running the test cases

Note that a job *runs* on a virtual machine (e.g., a Linux machine when `ubuntu-latest` is specified). Hence, the repository will need to be cloned in that virtual machine and the necessary compiler/interpreter installed. Then the test cases can be run.

The standard step to clone the repository in the virtual machine can be seen in all three previous projects.

```yaml
steps:
- name: Checkout repository
  uses: actions/checkout@master
```

The remaining steps of installing a compiler/interpreter and running the test cases will be different based on your language selection.