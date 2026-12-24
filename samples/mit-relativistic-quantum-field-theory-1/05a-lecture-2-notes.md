<!-- pdf2md:added -->
[← Lecture 1 Notes](04a-lecture-1-notes.md) · [Contents](00-contents.md) · [Lecture 2: transcript](05-lecture-2-symmetries-and-conservation-laws.md) · [Lecture 3 Notes →](06a-lecture-3-notes.md)

---

# Lecture 2 Notes

<sup>Lecture 2 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=a2mMA4M-V9M), the text between them is rewritten from the [transcript](05-lecture-2-symmetries-and-conservation-laws.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-2-feb-8-2023"></a>Lecture 2 (Feb. 8, 2023)

_Symmetries and conservation laws: definition of a symmetry, continuous and discrete, global and local symmetries, Noether's theorem and its proof; the concept of quantum fields; why relativistic quantum mechanics does not exist._

<a id="s-2-1"></a>

## 2.1 Recap: Classical Field Theory

<sup>[▶ 0:11](https://www.youtube.com/watch?v=a2mMA4M-V9M&t=11s)</sup>

First, a convention that was not mentioned last time. We always use the metric of Minkowski spacetime

<a id="eq-2.1"></a>

```math
\eta_{\mu \nu} = \begin{pmatrix} -1 & & & 0 \\ & 1 & & \\ & & 1 & \\ 0 & & & 1 \end{pmatrix} , \qquad \text{(2.1)}
```

with $`-1`$ for the time component and $`+1`$ for the spatial components.

In the last lecture we talked about the principle of locality, which is a powerful principle. It leads naturally to the concept of fields. When we talk about fields abstractly, we denote them by

<a id="eq-2.2"></a>

```math
\phi_{a} ( \vec{x} , t ) , \qquad \text{(2.2)}
```

where $`a`$ is a label for the different fields. The fields depend on the spatial coordinates and on time. The spatial dependence should be thought of as a label for the degrees of freedom: there are degrees of freedom at each point of space, and the time dependence describes their evolution. A classical field theory is therefore like classical mechanics, but with an infinite number of degrees of freedom, because there is a finite number of degrees of freedom at each point.

The principle of locality also implies that the action for these dynamical variables has a local form: it is always a single spacetime integral of a function, the Lagrangian density, of the fields at a point $`x`$ and their derivatives,

<a id="eq-2.3"></a>

```math
S = \int d^{4}x \, \mathcal{L} ( \phi_{a} ( x ) , \partial_{\mu} \phi_{a} ( x ) ) . \qquad \text{(2.3)}
```

As in classical mechanics, we can introduce the canonical momentum conjugate to the dynamical variable, here a momentum density conjugate to $`\phi_{a}`$ at each point, and the Hamiltonian density,

<a id="eq-2.4"></a>

```math
\pi_{a} ( \vec{x} , t ) = \frac{\partial \mathcal{L}}{\partial \dot{\phi}_{a} ( \vec{x} , t )} , \qquad \mathcal{H} = \pi_{a} \dot{\phi}_{a} - \mathcal{L} , \qquad \text{(2.4)}
```

where $`\dot{\phi}_{a}`$ is the time derivative of $`\phi_{a}`$ and $`a`$ is summed. The Hamiltonian is obtained by integrating the density over space,

<a id="eq-2.5"></a>

```math
H = \int d^{3} \vec{x} \; \mathcal{H} . \qquad \text{(2.5)}
```

Varying the action gives the equations of motion, which have the general form

<a id="eq-2.6"></a>

```math
\frac{\partial \mathcal{L}}{\partial \phi_{a}} - \partial_{\mu} \left( \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \phi_{a} )} \right) = 0 . \qquad \text{(2.6)}
```

When we study field theory, as with any other subject, we start with the simplest example: a single scalar field, with no index, $`\phi ( x )`$, depending on the spacetime point $`x`$. The simplest action for it, which can be written down from general principles, is

<a id="eq-2.7"></a>

```math
S = - \frac{1}{2} \int d^{4}x \left( \partial_{\mu} \phi \, \partial^{\mu} \phi + m^{2} \phi^{2} \right) . \qquad \text{(2.7)}
```

The sign is determined by the metric convention [(2.1)](#eq-2.1). The term $`m^{2} \phi^{2}`$ is a quadratic function of $`\phi`$ where last time we wrote a general function. The kinetic term comes from Lorentz symmetry: it is the simplest derivative term that respects Lorentz symmetry. More complicated terms are possible (the square of this term, for example), but this is the simplest one, and [(2.7)](#eq-2.7) is the first field theory we will study. For it, the momentum density and the equation of motion are

<a id="eq-2.8"></a>

```math
\pi = \dot{\phi} , \qquad \partial^{2} \phi - m^{2} \phi = 0 . \qquad \text{(2.8)}
```

The equation of motion is linear. This is a very simple theory, but we will see that it teaches us a lot about general field theories.

From the questions: $`\phi`$ here is a real field; it takes real values.

<a id="s-2-2"></a>

## 2.2 Symmetries

<sup>[▶ 7:08](https://www.youtube.com/watch?v=a2mMA4M-V9M&t=428s)</sup>

The second topic in our discussion of classical field theory is symmetries and conservation laws.

**2.2.1 Definition**

A theory with an action such as [(2.3)](#eq-2.3) is said to have a **symmetry** if there is a transformation of the dynamical variables,

<a id="eq-2.9"></a>

```math
\phi_{a} \to \phi_{a}' ( \phi_{b} ) , \qquad \text{(2.9)}
```

which leaves the action invariant. The new $`\phi_{a}'`$ can depend on all the fields. The prime means a different function; it does not mean a derivative.

**2.2.2 Examples: Translations and Lorentz Transformations**

<sup>[▶ 9:01](https://www.youtube.com/watch?v=a2mMA4M-V9M&t=541s)</sup>

Take the scalar field theory [(2.7)](#eq-2.7). Its symmetries include the following.

(i) **Translations.** Shift the coordinates by a constant,

<a id="eq-2.10"></a>

```math
x^{\mu} \to x^{\prime \mu} = x^{\mu} + a^{\mu} , \qquad \text{(2.10)}
```

where the $`a^{\mu}`$ are constants (a constant vector). A change of coordinates only changes the label of the field; the value of the field should not change. So the transformed field evaluated at the new point $`x'`$ is the same as the original field at the original point:

<a id="eq-2.11"></a>

```math
\phi' ( x' ) = \phi ( x ) . \qquad \text{(2.11)}
```

This is how a scalar field transforms under a general spacetime transformation: the label changes, the value does not. One can easily check (it is left as an exercise) that the action [(2.7)](#eq-2.7) is invariant under [(2.11)](#eq-2.11) with the change of $`x`$ in [(2.10)](#eq-2.10).

(ii) **Lorentz transformations.** These are another kind of transformation of the spacetime coordinates,

<a id="eq-2.12"></a>

```math
x^{\mu} \to x^{\prime \mu} = \Lambda^{\mu}{}_{\nu} x^{\nu} , \qquad \text{(2.12)}
```

where $`\Lambda^{\mu}{}_{\nu}`$ is a constant Lorentz transformation matrix. Under this coordinate transformation, $`\phi`$ again transforms as in [(2.11)](#eq-2.11). Because of the contraction $`\partial_{\mu} \phi \, \partial^{\mu} \phi`$, this is a symmetry. It is again left as an exercise; you do something similar in [problem set 1](39-problem-set-1.md).

**2.2.3 Continuous and Discrete Symmetries**

<sup>[▶ 13:56](https://www.youtube.com/watch?v=a2mMA4M-V9M&t=836s)</sup>

**Continuous symmetries** are transformations [(2.9)](#eq-2.9) that involve continuous parameters. Both (i) and (ii) are continuous symmetries. For translations the parameter is $`a^{\mu}`$, a four-vector, so four numbers, which can be changed arbitrarily and continuously: it can be $`0`$, it can be $`0.1`$ in all directions, and so on. Lorentz transformations contain six continuous parameters: three rotations, since there are three spatial directions, and three boosts.

In contrast, the action [(2.7)](#eq-2.7) also has symmetries that are not continuous. It is quadratic in $`\phi`$, so

<a id="eq-2.13"></a>

```math
\phi \to - \phi \qquad \text{(2.13)}
```

is a symmetry. There is also the symmetry called parity,

<a id="eq-2.14"></a>

```math
\vec{x} \to - \vec{x} , \qquad \text{(2.14)}
```

under which $`\phi`$ again transforms as in [(2.11)](#eq-2.11); one can check that this, too, is a symmetry. Neither of these involves a continuous parameter. They are called **discrete symmetries**. Both are $`Z_{2}`$ symmetries: doing the transformation twice gives back the identity.

**2.2.4 Global and Local Symmetries**

<sup>[▶ 18:35](https://www.youtube.com/watch?v=a2mMA4M-V9M&t=1115s)</sup>

There is another classification of symmetries.

- **Global symmetries**: the transformation parameters are spacetime independent. Both (i) and (ii) are examples: $`a^{\mu}`$ and $`\Lambda^{\mu}{}_{\nu}`$ are constants.
- **Local symmetries**: the transformation parameters are spacetime dependent. An example you may remember is the gauge transformation of electromagnetism. Later, when we come back to electromagnetism, we will see examples of local symmetries.

From the questions: a symmetry is defined through the action; by definition, a transformation that leaves the action invariant is a symmetry. In physical examples such a transformation also leaves the equations of motion invariant.

<a id="s-2-3"></a>

## 2.3 Conservation Laws: Noether's Theorem

<sup>[▶ 21:30](https://www.youtube.com/watch?v=a2mMA4M-V9M&t=1290s)</sup>

There is a simple but very deep connection between symmetries and conservation laws: any conservation law can be understood as a consequence of a symmetry. From classical mechanics you may remember:

- time translation symmetry ↔ energy conservation,
- spatial translation symmetry ↔ momentum conservation,
- rotational symmetry ↔ angular momentum conservation.

In classical field theory this can be generalized.

**Noether's theorem** (first discovered by Emmy Noether): any continuous global symmetry leads to a conservation law.

This holds whatever the kind of symmetry, not only for the familiar ones above: any time a system has a continuous global symmetry, it has a conservation law.

**2.3.1 Proof**

<sup>[▶ 25:20](https://www.youtube.com/watch?v=a2mMA4M-V9M&t=1520s)</sup>

An important aspect of a continuous symmetry is that, because it has a continuous parameter, it is continuously related to the identity. The trivial transformation, which does not transform at all, is $`a^{\mu} = 0`$ for translations, and $`\Lambda^{\mu}{}_{\nu}`$ equal to the identity matrix for Lorentz transformations. One can then consider an infinitesimal rotation or an infinitesimal boost, or translate by a very small $`a^{\mu}`$: a transformation very close to the identity, called an infinitesimal transformation. So any continuous global symmetry has an infinitesimal form. For a general transformation [(2.9)](#eq-2.9) close to the identity we can always write

<a id="eq-2.15"></a>

```math
\phi_{a} \to \phi_{a}' = \phi_{a} + \epsilon \, f_{a} ( \phi_{b} , \partial_{\mu} \phi_{b} ) , \qquad \text{(2.15)}
```

where $`\epsilon`$ is the infinitesimal transformation parameter (a very small $`a^{\mu}`$, a very small rotation angle or a very small boost; it can be any of those parameters) and $`f_{a}`$ is some function of the fields and their derivatives. We write

<a id="eq-2.16"></a>

```math
\hat{\delta} \phi_{a} \equiv \epsilon f_{a} , \qquad \text{(2.16)}
```

where $`\hat{\delta}`$ denotes an infinitesimal symmetry transformation. It is not a general variation; it is this specific transformation.

Since this is a symmetry, by definition the action is invariant under it,

<a id="eq-2.17"></a>

```math
\hat{\delta} S = 0 . \qquad \text{(2.17)}
```

Because $`S`$ is the integral of $`\mathcal{L}`$, this means that the variation of the Lagrangian density must be a total derivative. Since $`\epsilon`$ is small, we only need to keep track of the first order in $`\epsilon`$, and the variation of $`\mathcal{L}`$ must be proportional to $`\epsilon`$. So we must have

<a id="eq-2.18"></a>

```math
\hat{\delta} \mathcal{L} = \epsilon \, \partial_{\mu} K^{\mu} \qquad \text{(2.18)}
```

for some $`K^{\mu}`$, which can be zero; in that case the Lagrangian density itself is invariant. Equation [(2.18)](#eq-2.18) is the constraint imposed by the symmetry. We assume that the theory has the symmetry, and we want to see what this constraint tells us about the theory.

> [!NOTE]
> **Note by Claude.** The lecture does not show how a spacetime transformation such as [(2.11)](#eq-2.11) takes the form [(2.15)](#eq-2.15). For a small translation, [(2.11)](#eq-2.11) says $`\phi' ( x ) = \phi ( x - a ) = \phi ( x ) - a^{\mu} \partial_{\mu} \phi ( x )`$ to first order: the $`a^{\mu}`$ are the parameters $`\epsilon`$, and $`f`$ is $`- \partial_{\mu} \phi`$, which is why $`f_{a}`$ may depend on derivatives of the fields. The Lagrangian density changes in the same way, $`\hat{\delta} \mathcal{L} = - a^{\mu} \partial_{\mu} \mathcal{L}`$, which is a total derivative: an example in which $`K^{\mu}`$ is not zero. This is worked out in [problem set 1](39-problem-set-1.md), problem 4.

For this purpose we simply carry out the variation. Since $`\mathcal{L}`$ is a function of $`\phi_{a}`$ and $`\partial_{\mu} \phi_{a}`$,

<a id="eq-2.19"></a>

```math
\hat{\delta} \mathcal{L} = \frac{\partial \mathcal{L}}{\partial \phi_{a}} \, \hat{\delta} \phi_{a} + \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \phi_{a} )} \, \partial_{\mu} \hat{\delta} \phi_{a} . \qquad \text{(2.19)}
```

Now we use the equation of motion [(2.6)](#eq-2.6),

<a id="eq-2.20"></a>

```math
\frac{\partial \mathcal{L}}{\partial \phi_{a}} = \partial_{\mu} \left( \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \phi_{a} )} \right) , \qquad \text{(2.20)}
```

in the first term. Then the two terms combine into a total derivative, which must be equal to the right-hand side of [(2.18)](#eq-2.18):

<a id="eq-2.21"></a>

```math
\hat{\delta} \mathcal{L} = \partial_{\mu} \left( \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \phi_{a} )} \, \hat{\delta} \phi_{a} \right) = \epsilon \, \partial_{\mu} K^{\mu} . \qquad \text{(2.21)}
```

Inserting $`\hat{\delta} \phi_{a} = \epsilon f_{a}`$ and bringing both sides together, we conclude

<a id="eq-2.22"></a>

```math
\partial_{\mu} \left( \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \phi_{a} )} \, f_{a} - K^{\mu} \right) = 0 . \qquad \text{(2.22)}
```

If we call the combination in the brackets $`J^{\mu}`$, we have a conservation equation:

<a id="eq-2.23"></a>

```math
J^{\mu} = \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \phi_{a} )} \, f_{a} - K^{\mu} , \qquad \partial_{\mu} J^{\mu} = 0 . \qquad \text{(2.23)}
```

A conservation law is just this: a vector that satisfies this equation. $`J^{\mu}`$ is called the **conserved current**.

**2.3.2 The Continuity Equation and the Conserved Charge**

<sup>[▶ 39:40](https://www.youtube.com/watch?v=a2mMA4M-V9M&t=2380s)</sup>

You may have seen [(2.23)](#eq-2.23) in electromagnetism, where it is called the continuity equation. Writing the components explicitly,

<a id="eq-2.24"></a>

```math
J^{\mu} = ( J^{0} , \vec{J} ) , \qquad \partial_{0} J^{0} + \nabla \cdot \vec{J} = 0 . \qquad \text{(2.24)}
```

The zeroth component can be considered as some kind of density; its time variation is given by the divergence of the current. In particular, we can define a **charge**, the integral of $`J^{0}`$ over all of space,

<a id="eq-2.25"></a>

```math
Q = \int d^{3} \vec{x} \; J^{0} . \qquad \text{(2.25)}
```

Integrate both sides of [(2.24)](#eq-2.24) over the total volume. The first term becomes $`\partial_{0} Q`$. The second term is a total derivative, which can be converted into a boundary term by Gauss's law; normally the current vanishes at infinity. So we have charge conservation,

<a id="eq-2.26"></a>

```math
\partial_{0} Q = 0 . \qquad \text{(2.26)}
```

In classical mechanics one normally has only an equation like [(2.26)](#eq-2.26). The equation $`\partial_{\mu} J^{\mu} = 0`$ is the field theory version of a conservation law: it is the spacetime version, and it is stronger.

From the questions:

- To check whether a symmetry is continuous, write down the transformation explicitly and see whether it contains a continuous parameter. In [(2.13)](#eq-2.13) there is no transformation parameter; for translations and Lorentz transformations one sees the parameters explicitly.
- Why [(2.17)](#eq-2.17) implies [(2.18)](#eq-2.18): put the variation inside the integral, $`\hat{\delta} S = \int d^{4}x \, \hat{\delta} \mathcal{L}`$. If this integral is zero, the integrand has to be a total derivative.
- The formulation [(2.15)](#eq-2.15) is general. The transformation need not be a spacetime transformation; it can be any abstract symmetry. A change of $`x`$ does not have to be kept separately, because $`x`$ is a dummy variable in the action: it is integrated over.
- In principle the transformation can involve as many derivatives of the fields as one wants; [(2.15)](#eq-2.15) is written with first derivatives for simplicity. Normally, if the action contains only first derivatives, the symmetry transformations also involve only first derivatives.
- What $`J^{\mu}`$ is in a given case: for a specific Lagrangian and a specific transformation one can find $`f_{a}`$ and $`K^{\mu}`$ explicitly, and from them $`J^{\mu}`$. You do this in the problem set.
- If the symmetry is not global: what we proved is called the first Noether theorem, for $`\epsilon`$ independent of spacetime. When $`\epsilon`$ depends on spacetime, it is inside the total derivative and cannot be taken out, and the story changes; there is a second Noether theorem. For local symmetries, instead of conservation laws, one finds that some parts of the equations of motion are redundant.
- It is enough to understand a continuous symmetry near the identity, however complicated the symmetry is. Any finite transformation can be built up by adding infinitesimal transformations, so the infinitesimal transformation essentially determines the full finite transformation, up to some global or topological structure. This is something you may have seen already in quantum mechanics. Each step is a symmetry, so the sum is still a symmetry; the same holds for a sequence of different symmetries, since something that is invariant stays invariant under the next transformation.
- For discrete symmetries there is in general no such conservation law and no current. Sometimes one can still define a discrete quantum number that is conserved, as in the case of parity.

<a id="s-2-4"></a>

## 2.4 From Classical Fields to Quantum Fields

<sup>[▶ 46:15](https://www.youtube.com/watch?v=a2mMA4M-V9M&t=2775s)</sup>

This concludes our very quick discussion of the important features of classical field theory. With this preparation we can start thinking about quantum fields, and it is a good place to pause and restate the goal of quantum field theory.

Classical field theory is classical mechanics with an infinite number of degrees of freedom. We now want to quantize this infinite number of degrees of freedom, and that is quantum field theory: we want to understand the quantum dynamics of fields $`\phi_{a}`$. An example is electromagnetism. We have the electric and magnetic fields $`\vec{E}`$, $`\vec{B}`$ and the Maxwell equations, which one can solve; this defines a classical field theory. We will see how to quantize such a system, so that the electric and magnetic fields are quantum mechanical. We start with the simplest field theory, the scalar field theory. Then we go to the Dirac theory, which describes the electron, and eventually to the theory of the electromagnetic field. This is quantum electrodynamics (QED), the endpoint of this course.

**2.4.1 Recall: From Classical Mechanics to Quantum Mechanics**

<sup>[▶ 48:45](https://www.youtube.com/watch?v=a2mMA4M-V9M&t=2925s)</sup>

Before going from classical field theory to quantum field theory, recall how one goes from classical mechanics, with a small number of degrees of freedom, to quantum mechanics. Take the simplest case, a single degree of freedom $`x ( t )`$: a particle in one dimension. The goal of classical mechanics is to solve the equation of motion of $`x ( t )`$; once that is solved, we are done. In quantum mechanics the classical dynamical variable becomes a quantum operator, and its equation of motion becomes the Heisenberg equation for this operator:

<a id="eq-2.27"></a>

```math
x ( t ) \to \hat{x} ( t ) , \qquad \text{equation of motion of } x ( t ) \to \text{Heisenberg equation of } \hat{x} ( t ) . \qquad \text{(2.27)}
```

There are two ways to describe quantum mechanics.

(1) **Schrödinger picture.** One has a wave function and operators,

<a id="eq-2.28"></a>

```math
\psi ( x , t ) , \qquad \hat{x} , \; \hat{p} , \ldots \qquad \text{(2.28)}
```

where $`\hat{p}`$ is the conjugate momentum. The operators are constant; they do not depend on time. The wave function is a function of the eigenvalues of the operator: the $`x`$ in $`\psi ( x , t )`$ should be understood as the eigenvalues of $`\hat{x}`$. One solves the evolution equation for $`\psi`$, and once $`\psi`$ is found, one can calculate any quantity one wants: expectation values, amplitudes, and so on.

(2) **Heisenberg picture.** The dynamical quantities are the operators, which now depend on time, and the state,

<a id="eq-2.29"></a>

```math
\hat{x} ( t ) , \; \hat{p} ( t ) , \qquad | \psi \rangle . \qquad \text{(2.29)}
```

One solves the Heisenberg equations for the operators. The state does not evolve with time. Once the Heisenberg equations are solved, one can again evaluate expectation values in any state one is interested in.

**2.4.2 Quantum Fields**

<sup>[▶ 53:05](https://www.youtube.com/watch?v=a2mMA4M-V9M&t=3185s)</sup>

In field theory we do the same thing. The classical fields become quantum operators, and the classical equations of motion, which we derived, become the Heisenberg equations:

<a id="eq-2.30"></a>

```math
\phi ( \vec{x} , t ) \to \hat{\phi} ( \vec{x} , t ) , \qquad \text{classical equation of motion of } \phi \to \text{Heisenberg equation for } \hat{\phi} . \qquad \text{(2.30)}
```

Remember that in field theory $`\vec{x}`$ is just a label of the points of space. It is not a dynamical variable. The notation is a little unfortunate: in classical mechanics $`x`$ is the dynamical variable, but in field theory it is a label, and the dynamical variable is $`\phi`$ itself. It is $`\phi`$ that becomes an operator.

Again there are two pictures.

(1) **Schrödinger picture.** In quantum mechanics, $`\psi ( x , t )`$ is a function of the eigenvalues of the dynamical variable. Pushing the analogy further, in quantum field theory the wave function should be

<a id="eq-2.31"></a>

```math
\Psi [ \phi ( \vec{x} ) , t ] , \qquad \hat{\phi} ( \vec{x} ) , \qquad \text{(2.31)}
```

where the $`\phi ( \vec{x} )`$ are the eigenvalues of $`\hat{\phi} ( \vec{x} )`$. In the Schrödinger picture $`\hat{\phi}`$ does not evolve with time. The wave function has become a functional, because its argument is itself a function of space. One solves the Schrödinger equation for $`\Psi`$.

(2) **Heisenberg picture.** One forgets about the wave function and looks at the evolution of the operators,

<a id="eq-2.32"></a>

```math
\hat{\phi} ( \vec{x} , t ) , \qquad | \psi \rangle . \qquad \text{(2.32)}
```

$`\hat{\phi} ( \vec{x} , t )`$ obeys the Heisenberg equations, which are just the quantum version of the classical equations for $`\phi`$. The state does not change with time. Once the operator equations are solved, one can calculate expectation values in any state one wants.

Now one can see the difference. In the Schrödinger picture we have to deal with a beast: the wave functional $`\Psi`$ of all possible values of a function in space. With several fields this is a hugely complicated thing, and one has to write down the Schrödinger equation for it. In the Heisenberg picture we just solve the analog of the classical equation of motion, which we have already written down, now interpreted as a quantum operator equation. That is why **in quantum field theory we almost always use the Heisenberg picture**. We rarely think about the wave function, even though it can be useful in some problems. From now on we will not talk about the Schrödinger picture.

It is therefore very important that you remind yourself of quantum mechanics in the Heisenberg picture, since most of your earlier quantum mechanics classes were probably all in the Schrödinger picture, solving the Schrödinger equation. Change the perspective and think of everything in terms of the Heisenberg picture; that makes quantum field theory much easier.

From the questions:

- In the Schrödinger picture, $`\vec{x}`$ is a label of $`\hat{\phi} ( \vec{x} )`$, and the operators do not evolve, so they carry no time; this is the analog of $`\hat{x}`$ in quantum mechanics. The time dependence is in the wave function, which is a function of the possible eigenvalues of $`\hat{\phi}`$.
- Without a wave function, probabilities and expectation values are obtained as in quantum mechanics. There is still a Hilbert space, and $`| \psi \rangle`$ is some state one is interested in; only, in studying the evolution, one evolves the operators and not the states. At this level there is no difference between quantum field theory and quantum mechanics: translate everything you learned about Schrödinger evolution into the Heisenberg picture.
- In quantum field theory there are preferred states. One often works with the vacuum state: in QED, for example, the quantum electric and magnetic fields are in the vacuum most of the time. More precisely, the states we are interested in are states close to the vacuum, in which the vacuum is excited a little (in the vacuum itself there is nothing). This is a large part of the reason why the Heisenberg picture is convenient: one does not have to consider general states.

<a id="s-2-5"></a>

## 2.5 Relativistic Quantum Mechanics

<sup>[▶ 1:03:50](https://www.youtube.com/watch?v=a2mMA4M-V9M&t=3830s)</sup>

Before going into quantum field theory, a short discussion of relativistic quantum mechanics. Most of the quantum mechanics you have learned is non-relativistic. What should we get if we combine special relativity with quantum mechanics?

Naively, one gets relativistic quantum mechanics, and some old quantum mechanics books do discuss it. But that is not a correct statement. The reason you do not learn much about relativistic quantum mechanics now is that, strictly speaking, relativistic quantum mechanics does not exist. Whenever one combines quantum mechanics with special relativity, one gets quantum field theory:

<a id="eq-2.33"></a>

```math
\text{special relativity} + \text{QM} \to \text{QFT} . \qquad \text{(2.33)}
```

Quantum field theory is forced on us if we want to unify special relativity and quantum mechanics. This is so even if we do not want to talk about fields and only want to talk about particles: unifying the two still leads automatically to quantum field theory. We now explain why, so that you have a better appreciation of quantum field theory.

**2.5.1 The Klein-Gordon Equation**

<sup>[▶ 1:06:51](https://www.youtube.com/watch?v=a2mMA4M-V9M&t=4011s)</sup>

Let us try to generalize what is done in non-relativistic quantum mechanics. Suppose you are someone in 1926: quantum mechanics has just been discovered, non-relativistic quantum mechanics is understood, and you want to generalize it to special relativity.

In non-relativistic quantum mechanics, the Schrödinger equation is derived from the dispersion relation of a non-relativistic particle,

<a id="eq-2.34"></a>

```math
E = \frac{\vec{p}^{\, 2}}{2 m} , \qquad \text{(2.34)}
```

by the replacement (forgetting about $`\hbar`$)

<a id="eq-2.35"></a>

```math
E \to i \partial_{t} , \qquad \vec{p} \to - i \nabla . \qquad \text{(2.35)}
```

The dispersion relation then becomes the Schrödinger equation for a free non-relativistic particle,

<a id="eq-2.36"></a>

```math
i \frac{\partial}{\partial t} \psi ( \vec{x} , t ) = - \frac{1}{2 m} \nabla^{2} \psi ( \vec{x} , t ) , \qquad \text{(2.36)}
```

to which one can then add potentials, and so on.

In the relativistic case we do the same thing, starting from the relativistic dispersion relation,

<a id="eq-2.37"></a>

```math
E^{2} = \vec{p}^{\, 2} + m^{2} . \qquad \text{(2.37)}
```

With the replacement [(2.35)](#eq-2.35) it becomes

<a id="eq-2.38"></a>

```math
- \partial_{t}^{2} \psi ( \vec{x} , t ) = - \nabla^{2} \psi + m^{2} \psi . \qquad \text{(2.38)}
```

Putting everything on the same side and combining the derivatives,

<a id="eq-2.39"></a>

```math
\partial_{\mu} \partial^{\mu} \psi ( \vec{x} , t ) - m^{2} \psi ( \vec{x} , t ) = 0 . \qquad \text{(2.39)}
```

This is the **Klein-Gordon equation**. It looks familiar: it is the equation of motion [(2.8)](#eq-2.8) of the simplest free scalar field theory. But here the interpretation is very different. In quantum mechanics $`\psi`$ is not a field. It is the wave function of a single particle: $`\psi ( \vec{x} , t )`$ is the amplitude for the particle to be at the spatial location $`\vec{x}`$ at time $`t`$, and its square gives the probability. It does not describe a field, even though it obeys the same equation as the field theory we wrote down earlier.

This is what Klein and Gordon did. They tried to generalize non-relativistic quantum mechanics to relativistic quantum mechanics and wrote down this equation, the first equation of relativistic quantum mechanics ("now we are immortal"). It was soon realized that, if one wants to interpret it as the equation for a wave function, there are various problems.

**2.5.2 Immediate Difficulties**

<sup>[▶ 1:12:03](https://www.youtube.com/watch?v=a2mMA4M-V9M&t=4323s)</sup>

[(2.36)](#eq-2.36) is the wave equation for a non-relativistic particle. In relativistic quantum mechanics one would interpret [(2.39)](#eq-2.39) as the wave equation for a single relativistic particle. There are some immediate difficulties with this.

(i) **No quantity can be used as a probability density.** From the Schrödinger equation [(2.36)](#eq-2.36) one can derive an equation for a conserved probability, and that equation says that $`| \psi |^{2}`$ should be interpreted as the probability density. A probability density must by definition satisfy two conditions: it is (a) non-negative and (b) conserved. The Schrödinger equation allows such a quantity. The Klein-Gordon equation does not. You show this yourself in [problem set 2](41-problem-set-2.md).

> [!NOTE]
> **Note by Claude.** More precisely, as [problem set 2](41-problem-set-2.md), problem 1, has it: the Klein-Gordon equation does have a conserved density, $`\rho = \frac{i}{2 m} ( \psi^{*} \partial_{t} \psi - \psi \partial_{t} \psi^{*} )`$ (equation (20) there), but it fails condition (a). For a plane wave $`\psi = e^{- i E t + i \vec{k} \cdot \vec{x}}`$ it is $`\rho = E / m`$, which is negative for the negative-energy solutions of (ii) below.

(ii) **Negative energies.** Taking the square root of [(2.37)](#eq-2.37) to find the energy gives two solutions,

<a id="eq-2.40"></a>

```math
E = \pm \sqrt{\vec{p}^{\, 2} + m^{2}} . \qquad \text{(2.40)}
```

In contrast, the non-relativistic relation [(2.34)](#eq-2.34) has only positive energy. Classically, one can just ignore the negative branch and throw it away. Quantum mechanically this is not possible: once one has the equation [(2.39)](#eq-2.39), one automatically has the negative-energy solutions. The dispersion relation $`E`$ as a function of $`| \vec{p} |`$ has a positive branch and a negative branch, and in quantum mechanics there are energy levels on both.

![Figure 2.1](images/notes-lec02-fig1.svg)

_Figure 2.1: the two branches of [(2.40)](#eq-2.40), $`E`$ against $`| \vec{p} |`$, with energy levels on each; the arrow is a transition from a level of the positive branch to a level of the negative branch (board at ▶ 1:18:20)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 1:18:20](images/notes-lec02-fig1.png)

</details>

A particle on the upper branch has a higher energy than a particle on the lower branch. Quantum mechanically there is always a non-zero probability for a particle to go from a higher energy level to a lower one, just as an excited hydrogen atom always goes to a lower level. So the negative branch cannot be avoided; one cannot just throw it away. This leads to an **instability**: the energy can be infinitely negative, all the particles would go to infinitely negative energies, and the system would be in big trouble.

These two are the most prominent problems. People tried many different ways to avoid them, including some very ingenious solutions, which we will not go into.

**2.5.3 The Fundamental Reason**

<sup>[▶ 1:18:15](https://www.youtube.com/watch?v=a2mMA4M-V9M&t=4695s)</sup>

Even if those problems could be addressed, relativistic quantum mechanics would still not make sense, for a very fundamental reason. The difficulties above are rather superficial reasons why the equation does not quite work; there is a more fundamental reason why relativistic quantum mechanics does not make sense even as a concept.

A wave function describes the amplitude for a single particle to be at the point $`\vec{x}`$ at time $`t`$. For two particles, one introduces the locations of particle 1 and of particle 2:

<a id="eq-2.41"></a>

```math
\psi ( \vec{x} , t ) , \qquad \psi ( \vec{x}_{1} , \vec{x}_{2} , t ) . \qquad \text{(2.41)}
```

To describe three particles one has to introduce more $`\vec{x}`$'s. That is what is done in non-relativistic quantum mechanics, and there it makes sense, because there is no mixing between the different sectors (a single particle, two particles, and so on): in a non-relativistic system, particles cannot be created or destroyed.

In a relativistic system particles can always be created. With enough energy, new particles are created: electrons are pair-created, which happens in accelerators all the time, and electrons can annihilate into photons. The number of particles is not conserved, so this kind of wave function does not even make sense as a concept.

It means that, whenever special relativity and quantum mechanics are put together, one must have a framework that can describe an arbitrary number of particles at the same time, since the number of particles can change all the time through creation and annihilation. This cannot be achieved by a wave function. Miraculously, it can be achieved by field theory. A field theory, once quantized, automatically gives a framework that describes an arbitrary number of particles in a unified manner: a single particle, two particles, any number of particles. This is one of the magic properties of field theory, and it is why field theory plays such an important role in particle physics: the excitations of fields automatically provide the mechanism to describe an arbitrary number of particles.

---

[← Lecture 1 Notes](04a-lecture-1-notes.md) · [Contents](00-contents.md) · [Lecture 2: transcript](05-lecture-2-symmetries-and-conservation-laws.md) · [Lecture 3 Notes →](06a-lecture-3-notes.md)
